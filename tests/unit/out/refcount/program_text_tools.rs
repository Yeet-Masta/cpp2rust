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
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Json>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Json>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Json>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Json>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Json>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Json>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false__ { type DifferenceType = isize ; type ValueType = (Value<i8>, Value<CxxVector<Vec<i8>>>) ; type Pointer = Ptr< (Value<i8>, Value<CxxVector<Vec<i8>>>) > ; type Reference = LvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true__ { type DifferenceType = isize ; type ValueType = (Value<i8>, Value<CxxVector<Vec<i8>>>) ; type Pointer = Ptr< (Value<i8>, Value<CxxVector<Vec<i8>>>) > ; type Reference = LvalueRef<Const<(Value<i8>, Value<CxxVector<Vec<i8>>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_void_ {}
impl std_greater_void_ {
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } > { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_void_ {}
impl std_less_void_ {
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
                )
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_char_ {}
impl std_less_char_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i8>>,
        b: LvalueRef<Const<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ ((a.read()) as i32) } < { ((b.read()) as i32) });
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_0 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<Json>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>
{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i8 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<Json>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)> >>, args: LvalueRef<Const<(Value<i8>, Value<CxxVector<Vec<i8>>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)> >>, args: RvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>
{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>
{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >,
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
pub fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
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
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >,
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
pub fn __cpp2rust_copied_11(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_12(
    __return: Ptr<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_13(
    __return: Ptr<CxxAllocator<Vec<i8>>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_14(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_15(
    a: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_17(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_18(
    a: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_20(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_23(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_26(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<Json>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{}
impl std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub fn key ( value: LvalueRef<Const<(Value<i8>, Value<CxxVector<Vec<i8>>>) >>, ) -> LvalueRef<Const<i8 >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Json>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Json>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_8 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Json>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________ { position : <std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >::default() , } } } }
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
libcc2rs::shared_static!(
    pub static npos_27: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(
            ({ std_basic_string_view_char__std_char_traits_char__::__length((chars).clone()) }),
        );
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            std::process::abort();
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                this.with(|__s| __s.data_.clone()).offset((pos) as isize),
                if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
                    n
                } else {
                    (this.with(|__s| __s.size_)).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_28(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_28(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub fn find_45(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while (pos < this.with(|__s| __s.size_)) {
            'for_body: {
                if ({
                    char_traits_eq_29(
                        LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_29(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub fn operator_eq_30(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_cmp_31(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_shl_32(
    out: LvalueRef<Stream>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    return LvalueRef::bind({
        let mut __tmp_1 = {
            {
                let mut __tmp_2 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __tmp_3 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __v = Vec::with_capacity((__tmp_3) + 1);
                (__tmp_2).with_slice((__tmp_3), |__s| __v.extend_from_slice(__s));
                __v.push(0);
                __v
            }
        };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_1))));
        (out).clone()
    });
}
pub fn operator_literal_sv_33(
    mut chars: Ptr<i8>,
    mut n: usize,
) -> std_basic_string_view_char__std_char_traits_char__ {
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            (chars).clone(),
            n,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__
{
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    delimiter_: Ptr<i8>,
}
impl std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { pub  fn constructor_2(this: Ptr<Self>, stream: LvalueRef<Stream >, mut delimiter: Ptr< i8 > , ) { let stream = stream.as_pointer(); field!(this, stream_).write((( stream ) ).clone() ); field!(this, delimiter_).write((delimiter ).clone() ); } pub fn operator_assign_3 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > { let this = this.as_pointer(); let value = value.const_cast(); { let mut __tmp_4 = { ((*value.upgrade().deref()) ).clone() }; this .with(|__s| __s . stream_ .clone()) .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_4 )))); } ;
if ! ( ( this .with(|__s| __s . delimiter_ .clone()) ).is_null() ) { { let mut __tmp_5 = { this .with(|__s| __s . delimiter_ .clone())  }; let __bytes = (__tmp_5 ).to_c_u8_bytes(); this .with(|__s| __s . stream_ .clone()) .with_mut(|__v: &mut Stream| __v.put_str(&__bytes)); } ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { type DifferenceType = isize ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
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
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        {
            temporary!(__tmp_6: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_6 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_34(
                    field_ptr!(this, value),
                    LvalueRef::bind((args).clone()),
                    LvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        };
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<std___cpp2rust_list_link>
    for std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_list_link {  fn downcast(__p: Ptr< std___cpp2rust_list_link > ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_list_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = BidirectionalIteratorTag ; }
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_list_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_35(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_36(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); ( { __cpp2rust_copied_13 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
{ temporary!(__tmp_7: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_52_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) } ;
} pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, end_).write(other.with(|__s| __s . end_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_list_link >::default() ) ;
field!(other, end_) .write( __rhs ) ;
( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . end_ .clone()) .with(|__s| __s . previous .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . end_ .clone()) , (( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
} pub fn erase_54 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_list_link > = position . __link_ .with(|__s| __s . next .clone()) ;
;
;
( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__unlink ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_55 ( this: LvalueRef<Self> , first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_36 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { { temporary!(__tmp_9: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_8, std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__tmp_8.as_pointer(), LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::erase_54 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_list_link > = this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ({ (link ).clone() } != { this .with(|__s| __s . end_ .clone())  }) { let mut next : Ptr< std___cpp2rust_list_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , ) } ) ;
link = (next ).clone() ;
} ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , end_) ).bind_lvalue(), (field_ptr!(other , end_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_10: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_10 = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_35 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_10.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ;
} std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . end_ .clone()) , next) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this .with(|__s| __s . end_ .clone()) , previous) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __link ( this: LvalueRef<Self> , mut next : Ptr< std___cpp2rust_list_link > , mut link : Ptr< std___cpp2rust_list_link > , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); field!(link , next) .write( (next ).clone() ) ;
field!(link , previous) .write( next .with(|__s| __s . previous .clone()) ) ;
field!(next .with(|__s| __s . previous .clone()) , next) .write( (link ).clone() ) ;
field!(next , previous) .write( (link ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __unlink ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_list_link > , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); field!(link .with(|__s| __s . previous .clone()) , next) .write( link .with(|__s| __s . next .clone()) ) ;
field!(link .with(|__s| __s . next .clone()) , previous) .write( link .with(|__s| __s . previous .clone()) ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) ;
} pub fn assign_15_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let position : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this.clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_11: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ! ( ( { temporary!(__tmp_11 = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_35 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , ) } ) ) ) && ( ! ( ( { operator_eq_36 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) ) } { match ((( { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() , (( { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ,) { (__tmp_12, __tmp_13,) => { {__tmp_12 .write( ({ ((*__tmp_13.upgrade().deref()) ).clone() }) ) ;
} } } ;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} if ( { operator_eq_36 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_14: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::erase_55 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(position .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) } ;
} else { { temporary!(__tmp_15: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_52_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , ) } ) } ;
} } pub fn emplace_back_46_class_std_basic_string_view_char__ref ( this: LvalueRef<Self> , args: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . end_ .clone()) , (( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_75_class_std_basic_string_view_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
return LvalueRef ::bind ( (( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::back_38 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) ;
} pub fn insert_52_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let mut before : Ptr< std___cpp2rust_list_link > = position . __link_ .with(|__s| __s . previous .clone()) ;
;
;
'loop_: while ! ( ( { operator_eq_36 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), before .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __new_75_class_std_basic_string_view_char__ref ( this: LvalueRef<Self> , args: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . end_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { if ( { __cpp2rust_replaces_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , end_) ).bind_lvalue(), (field_ptr!(other , end_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<Json>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<Json>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(80)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(48)]
    pub value: (Value<Vec<i8>>, Value<Json>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i8>, Value<CxxVector<Vec<i8>>>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<i8 >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()) ) ;
CxxVector::construct(((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())), ()) ;
} ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: (Value<i8>, Value<CxxVector<Vec<i8>>>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
pub fn __cpp2rust_tree_next_37(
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
pub fn __cpp2rust_tree_previous_38(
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
pub fn __cpp2rust_tree_replace_39(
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
pub fn __cpp2rust_tree_rotate_left_40(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_39((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_41(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_39((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_42(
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
                ({ __cpp2rust_tree_rotate_left_40((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_41((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_41((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_40((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<Json>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_37 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_37 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Json>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Json>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Json>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Json>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Json>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Json>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<i8>, Value<CxxVector<Vec<i8>>>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_37 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_37 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type DifferenceType = isize ; type ValueType = (Value<i8>, Value<CxxVector<Vec<i8>>>) ; type Pointer = Ptr< (Value<i8>, Value<CxxVector<Vec<i8>>>) > ; type Reference = LvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ { type DifferenceType = isize ; type ValueType = (Value<i8>, Value<CxxVector<Vec<i8>>>) ; type Pointer = Ptr< (Value<i8>, Value<CxxVector<Vec<i8>>>) > ; type Reference = LvalueRef<Const<(Value<i8>, Value<CxxVector<Vec<i8>>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_43(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_44(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_void_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<Json>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<Json>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_void_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___class_Json__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_11 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_16 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_44 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_Json_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_38 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_42 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_18: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_18, ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_18.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_Json__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___class_Json__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<Json>) > , mut last : Ptr< (Value<Vec<i8>>, Value<Json>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_19: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_Json__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_Json__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<Json>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_Json_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<Json>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_char_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i8>, Value<CxxVector<Vec<i8>>>)>,
}
impl std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_char_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_12 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i8 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__lower_bound_79_char ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_20: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_20 = Rc::new(RefCell::new(( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_43 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_20.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_21: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__new_75_struct_std_pair_const_char__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i8 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i8 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_38 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_42 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ = ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = this.as_pointer(); { return { temporary!(__tmp_22: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_22, ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_22.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__new_75_const_struct_std_pair_const_char__class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_char ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i8 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_char__class_std_vector_class_std_basic_string_char______ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i8>, Value<CxxVector<Vec<i8>>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_char__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_char ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i8 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ >>, ) -> LvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ >, ) -> LvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___Json__std_less_void___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___Json__std_less_void___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_ > ) -> Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___>(offset_of_field!(std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___, __base))) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<Json>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_char__std_vector_std_basic_string_char____value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_char_,
}
impl std_map_char__std_vector_std_basic_string_char____value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ , }
impl Upcast<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_> for std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ {  fn upcast(__p: Ptr< std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > ) -> Ptr< std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______> for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_ > ) -> Ptr< std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(offset_of_field!(std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base))) } }
impl std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i8 >, ) -> LvalueRef<CxxVector<Vec<i8>> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_24: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_23: Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(((*((*temporary!(__tmp_24, ( { std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_24.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_>, Value<bool>) > , key: RvalueRef<i8 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__try_emplace_12_char ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_char ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_>, Value<bool>) > , key: RvalueRef<i8 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_25: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_25 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::__new_75_struct_std___cpp2rust_mapped_char ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Doc_Impl_ {}
impl std_default_delete_Doc_Impl_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Doc_Impl>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Doc_Impl>,
        _a1: LvalueRef<std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_>,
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
pub struct std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Doc_Impl>,
}
impl std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Doc_Impl>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Doc_Impl>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Doc_Impl_> =
            Rc::new(RefCell::new(<std_default_delete_Doc_Impl_>::default()));
        std_default_delete_Doc_Impl_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Doc_Impl>) {
        std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_,
}
impl std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Doc_Impl> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Doc_Impl> {
        let this = this.as_pointer();
        let mut p: Ptr<Doc_Impl> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Doc_Impl>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Doc_Impl>::null());
    }
}
pub fn make_unique_45(__return: Ptr<std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__>) {
    std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Doc_Impl as ZeroInitialization>::zero_init());
        Doc_Impl::constructor_1(__p.clone());
        __p
    });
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
impl std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { pub  fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<std_basic_string_view_char__std_char_traits_char__>) >, ) { let value = value.as_pointer(); field!(this, value_).write({ let __p = Ptr::alloc(<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<std_basic_string_view_char__std_char_traits_char__>)  as ZeroInitialization>::zero_init()); Constructor::construct((__p.clone()), (((value ).clone()).bind_rvalue(),)) ;
__p } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____
{
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<(
        Value<std_basic_string_view_char__std_char_traits_char__>,
        Value<std_basic_string_view_char__std_char_traits_char__>,
    )>,
}
impl std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn operator_arrow_24 ( this: LvalueRef<Self> , ) -> Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<std_basic_string_view_char__std_char_traits_char__>) > { let this = this.as_pointer(); return this .with(|__s| __s . value_ .clone()) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . value_ .clone()) ).is_null() ) ;
} pub fn has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . value_ .clone()) ).is_null() ) ;
} }
impl Destructible for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . value_ .clone()) .delete() ;
} }
impl Default for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { fn default() -> Self { { std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { value_ : Ptr::<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<std_basic_string_view_char__std_char_traits_char__>)>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
impl std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { }
pub type Json_K = u32;
pub const Json_K_N: Json_K = 0;
pub const Json_K_B: Json_K = 1;
pub const Json_K_D: Json_K = 2;
pub const Json_K_S: Json_K = 3;
pub const Json_K_A: Json_K = 4;
pub const Json_K_O: Json_K = 5;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_46 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_46 {
    pub fn b_(this: Ptr<Self>) -> Ptr<bool> {
        this.reinterpret_cast()
    }
    pub fn d_(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn s_(this: Ptr<Self>) -> Ptr<Ptr<Vec<i8>>> {
        this.reinterpret_cast()
    }
    pub fn a_(this: Ptr<Self>) -> Ptr<Ptr<CxxVector<Json>>> {
        this.reinterpret_cast()
    }    pub fn o_(this: Ptr<Self>) -> Ptr<Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ > >{
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct Json {
    #[offset(0)]
    k_: Json_K,
    #[offset(8)]
    #[byte_size(8)]
    anon_46: anon_46,
}
impl Json {
    fn kill(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((this.with(|__s| __s.k_) as i32) == (Json_K_S as i32)) {
            {
                let __p = (anon_46::s_(field_ptr!(this, anon_46)).read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        } else if ((this.with(|__s| __s.k_) as i32) == (Json_K_A as i32)) {
            {
                let __p = (anon_46::a_(field_ptr!(this, anon_46)).read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        } else if ((this.with(|__s| __s.k_) as i32) == (Json_K_O as i32)) {
            {
                let __p = (anon_46::o_(field_ptr!(this, anon_46)).read());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
        field!(this, k_).write(Json_K_N);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, k_).write(Json_K_N);
        field!(this, anon_46).write({
            let __u: Value<anon_46> =
                Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init()));
            anon_46::d_(__u.as_pointer()).write(0_f64);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        Json::constructor_1(this.clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut b: bool) {
        field!(this, k_).write(Json_K_B);
        field!(this, anon_46).write({
            let __u: Value<anon_46> =
                Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init()));
            anon_46::b_(__u.as_pointer()).write(b);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_4(this: Ptr<Self>, mut d: f64) {
        field!(this, k_).write(Json_K_D);
        field!(this, anon_46).write({
            let __u: Value<anon_46> =
                Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init()));
            anon_46::d_(__u.as_pointer()).write(d);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_5(this: Ptr<Self>, mut i: i32) {
        Json::constructor_4(this.clone(), (i as f64));
    }
    pub fn constructor_6(this: Ptr<Self>, mut s: Ptr<i8>) {
        {
            temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Json::constructor_7(
                this.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new({
                        let mut __bytes = (s).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn constructor_7(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, k_).write(Json_K_S);
        field!(this, anon_46).write({
            let __u: Value<anon_46> =
                Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init()));
            anon_46::s_(__u.as_pointer())
                .write(Ptr::alloc(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars())));
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_8(this: Ptr<Self>, a: ParameterObject<CxxVector<Json>>) {
        let a = a.as_pointer();
        field!(this, k_).write(Json_K_A);
        field!(this, anon_46).write({
            let __u: Value<anon_46> =
                Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init()));
            anon_46::a_(__u.as_pointer()).write({
                let __p = Ptr::alloc(<CxxVector<Json> as ZeroInitialization>::zero_init());
                CxxVector::construct((__p.clone()), (((a).clone()).bind_rvalue(),));
                __p
            });
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        o: ParameterObject<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >,
    ) {
        let o = o.as_pointer();
        field!(this, k_).write(Json_K_O);
        field!(this, anon_46).write({ let __u: Value<anon_46> = Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init())); anon_46::o_(__u.as_pointer()).write( { let __p = Ptr::alloc(<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___  as ZeroInitialization>::zero_init()); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_4(__p.clone(), RvalueRef::bind((o ).clone() )) ;
__p } ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
    pub fn constructor_10(this: Ptr<Self>, j: LvalueRef<Const<Json>>) {
        let j = j.const_cast();
        field!(this, k_).write(j.with(|__s| __s.k_));
        field!(this, anon_46).write({
            let __u: Value<anon_46> =
                Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init()));
            anon_46::d_(__u.as_pointer()).write(0_f64);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        switch!(match (this.with(|__s| __s.k_) as i32) {
            __v if __v == (Json_K_S as i32) => {
                anon_46::s_(field_ptr!(this, anon_46)).write({
                    Ptr::alloc(
                        (*(anon_46::s_(field_ptr!(j, anon_46)).read())
                            .upgrade()
                            .deref())
                        .clone(),
                    )
                });
                break;
            }
            __v if __v == (Json_K_A as i32) => {
                anon_46::a_(field_ptr!(this, anon_46)).write({
                    let __p = Ptr::alloc(<CxxVector<Json> as ZeroInitialization>::zero_init());
                    CxxVector::construct(
                        (__p.clone()),
                        ((anon_46::a_(field_ptr!(j, anon_46)).read()).bind_lvalue_const(),),
                    );
                    __p
                });
                break;
            }
            __v if __v == (Json_K_O as i32) => {
                anon_46::o_(field_ptr!(this , anon_46) ) .write( { let __p = Ptr::alloc(<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___  as ZeroInitialization>::zero_init()); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_3(__p.clone(), LvalueRef::bind((anon_46::o_(field_ptr!(j , anon_46) ).read()) )) ;
__p } ) ;
                break;
            }
            __v if __v == (Json_K_B as i32) => {
                anon_46::b_(field_ptr!(this, anon_46))
                    .write((anon_46::b_(field_ptr!(j, anon_46)).read()));
                break;
            }
            _ => {
                anon_46::d_(field_ptr!(this, anon_46))
                    .write((anon_46::d_(field_ptr!(j, anon_46)).read()));
            }
        });
    }
    pub fn constructor_11(this: Ptr<Self>, j: RvalueRef<Json>) {
        let j = j.as_pointer();
        field!(this, k_).write(Json_K_N);
        field!(this, anon_46).write({
            let __u: Value<anon_46> =
                Rc::new(RefCell::new(<anon_46 as ZeroInitialization>::zero_init()));
            anon_46::d_(__u.as_pointer()).write(0_f64);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        ({ Json::swap(LvalueRef::bind(this.clone()), LvalueRef::bind((j).clone())) });
    }
    pub fn copy_assign(this: LvalueRef<Self>, j: ParameterObject<Json>) -> LvalueRef<Json> {
        let j = j.as_pointer();
        let this = this.as_pointer();
        ({ Json::swap(LvalueRef::bind(this.clone()), LvalueRef::bind((j).clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, j: LvalueRef<Json>) {
        let this = this.as_pointer();
        let j = j.as_pointer();
        let t: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
        swap(
            (field_ptr!(this, k_)).bind_lvalue(),
            (field_ptr!(j, k_)).bind_lvalue(),
        );
        ({
            copy_n_47(
                (anon_46::d_(field_ptr!(this, anon_46))).reinterpret_cast::<i8>(),
                (::std::mem::size_of::<[i8; 8]>() as u64),
                t.decay(),
            )
        });
        anon_46::d_(field_ptr!(this, anon_46)).write((anon_46::d_(field_ptr!(j, anon_46)).read()));
        ({
            copy_n_47(
                t.decay(),
                (::std::mem::size_of::<[i8; 8]>() as u64),
                (anon_46::d_(field_ptr!(j, anon_46))).reinterpret_cast::<i8>(),
            )
        });
    }
}
impl Destructible for Json {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ Json::kill(LvalueRef::bind(this.clone())) });
    }
}
impl CopyAssignable for Json {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(__o, Json::constructor_10(LvalueRef::bind(src.const_cast())));
        Json::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for Json {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(__o, Json::constructor_11(RvalueRef::bind(src.as_pointer())));
        Json::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Doc {
    #[offset(0)]
    #[byte_size(8)]
    p_: std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__,
}
impl Doc {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_unique_45(field_ptr!(this, p_)) });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<Doc>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::constructor_6(
            field_ptr!(this, p_),
            RvalueRef::bind(field_ptr!(_a0, p_)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
struct Doc_Impl { #[offset(0)] #[byte_size(24)] pub lines : std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl Doc_Impl {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Doc_Impl>>) {
        let _a0 = _a0.const_cast();
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(field_ptr!(this, lines), LvalueRef::bind(field_ptr!(_a0 , lines) )) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Doc_Impl>) {
        let _a0 = _a0.as_pointer();
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(field_ptr!(this, lines), RvalueRef::bind(field_ptr!(_a0 , lines) )) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(field_ptr!(this, lines)) ;
    }
}
impl Doc {}
impl Destructible for Doc {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, p_)));
    }
}
impl Doc {}
impl Doc {
    pub fn add(
        this: LvalueRef<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<Doc> {
        let this = this.as_pointer();
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        ({
            std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_back_46_class_std_basic_string_view_char__ref ( LvalueRef::bind(field_ptr!(( { std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , p_) ) , ) } ) , lines) ) , LvalueRef ::bind ( s .as_pointer() ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Doc {
    pub fn str(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_27,
                    ({
                        literal_s_48(
                            __tmp_27.as_pointer(),
                            Ptr::<i8>::from_string_literal(b""),
                            0_usize,
                        )
                    })
                );
                accumulate_49(
                    __return.clone(),
                    ({
                        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(field_ptr!(( { std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , p_) ) , ) } ) , lines) ) , )
                    }),
                    ({
                        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(field_ptr!(( { std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , p_) ) , ) } ) , lines) ) , )
                    }),
                    ParameterObject::bind(__tmp_27.as_pointer()),
                    {
                        FnPtr::<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<Const<Vec<i8> >>,)>::new ( | __return: Ptr< Vec<i8> > , a : ParameterObject<Vec<i8> > , b: LvalueRef<Const<Vec<i8> >>, | { { let a = a.as_pointer(); let b = b.const_cast(); __return .write ( if ((*a.upgrade().deref()) ).len() <= 1 { (((*b.upgrade().deref()) ) ).clone() } else { {let mut __s = ({let mut __s = (a.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); __s.append_chars(&[(( '|' as i8 ) )]); __s} ); __s.append_chars(((*b.upgrade().deref()) ).chars()); __s} } ) ;
return ;
;
} } )
                    },
                )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static alive_50: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Counted_W1_ {}
impl Counted_W1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        (*alive_50.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Counted_W1_>>) {
        let _a0 = _a0.const_cast();
        (*alive_50.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<W1>> {
        let this = this.const_cast();
        return LvalueRef::bind(((this).clone()).derived_ptr::<W1>(offset_of_field!(W1, __base)));
    }
    pub fn tag(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __tmp2 = ({let mut __s = (Ptr::<i8 >::from_string_literal(b"<" ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_28, ( { W1::name ( LvalueRef::bind((( { Counted_W1_::self_ ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , __tmp_28.as_pointer() , ) } ) ) .upgrade().deref()) )); __s} ); __tmp2.pop(); (Ptr::<i8 >::from_string_literal(b">" ) ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2} } ) ;
        return;
    }
}
impl Destructible for Counted_W1_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*alive_50.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
libcc2rs::shared_static!(
    pub static alive_51: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Counted_W2_ {}
impl Counted_W2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        (*alive_51.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Counted_W2_>>) {
        let _a0 = _a0.const_cast();
        (*alive_51.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<W2>> {
        let this = this.const_cast();
        return LvalueRef::bind(((this).clone()).derived_ptr::<W2>(offset_of_field!(W2, __base)));
    }
    pub fn tag(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __tmp2 = ({let mut __s = (Ptr::<i8 >::from_string_literal(b"<" ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_29, ( { W2::name ( LvalueRef::bind((( { Counted_W2_::self_ ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , __tmp_29.as_pointer() , ) } ) ) .upgrade().deref()) )); __s} ); __tmp2.pop(); (Ptr::<i8 >::from_string_literal(b">" ) ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2} } ) ;
        return;
    }
}
impl Destructible for Counted_W2_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*alive_51.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct W1 {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Counted_W1_,
}
impl Upcast<Counted_W1_> for W1 {
    fn upcast(__p: Ptr<W1>) -> Ptr<Counted_W1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<W1> for Counted_W1_ {
    fn downcast(__p: Ptr<Counted_W1_>) -> Ptr<W1> {
        (__p).map_non_null(|__p| __p.derived_ptr::<W1>(offset_of_field!(W1, __base)))
    }
}
impl W1 {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"w1")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W1>>) {
        let _a0 = _a0.const_cast();
        Counted_W1_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W1>) {
        let _a0 = _a0.as_pointer();
        Counted_W1_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Counted_W1_::constructor_1(field_ptr!(this, __base));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct W2 {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Counted_W2_,
}
impl Upcast<Counted_W2_> for W2 {
    fn upcast(__p: Ptr<W2>) -> Ptr<Counted_W2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<W2> for Counted_W2_ {
    fn downcast(__p: Ptr<Counted_W2_>) -> Ptr<W2> {
        (__p).map_non_null(|__p| __p.derived_ptr::<W2>(offset_of_field!(W2, __base)))
    }
}
impl W2 {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"w2")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W2>>) {
        let _a0 = _a0.const_cast();
        Counted_W2_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W2>) {
        let _a0 = _a0.as_pointer();
        Counted_W2_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Counted_W2_::constructor_1(field_ptr!(this, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Money {
    #[offset(0)]
    pub c: i64,
}
pub fn operator_shr_52(is: LvalueRef<Stream>, m: LvalueRef<Money>) -> LvalueRef<Stream> {
    let is = is.as_pointer();
    let m = m.as_pointer();
    let mut d: i8 = 0_i8;
    let mut w: i64 = 0_i64;
    let mut f: i64 = 0_i64;
    if (!(*match ({
        is.with_mut(|__v: &mut Stream| __v.extract((&mut d)));
        (is).clone()
    },)
    {
        (__tmp_30,) => {
            __tmp_30.with_mut(|__v: &mut Stream| __v.extract((&mut w)));
            (__tmp_30).clone()
        }
    }
    .upgrade()
    .deref())
    .is_failed())
        && ((d as i32) == (('$' as i8) as i32))
        && (is.with_mut(|__v: &mut Stream| __v.get()) == (('.' as i8) as i32))
        && (!(*{
            is.with_mut(|__v: &mut Stream| __v.extract((&mut f)));
            (is).clone()
        }
        .upgrade()
        .deref())
        .is_failed())
    {
        field!(m, c).write(((w * 100_i64) + f));
    } else {
        is.with_mut(|__v: &mut Stream| __v.set_state((Stream::FAIL)));
    }
    return LvalueRef::bind((is).clone());
}
pub fn group_53(
    __return: Ptr< std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >,
    b: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    e: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    f: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> i8>,
) {
    let b = b.as_pointer();
    let e = e.as_pointer();
    let f: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> i8>> = Rc::new(RefCell::new(f));
    object!(m, std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_1());
    'loop_: while NotEqualComparable::is_not_equal(
        ((b).clone()).bind_lvalue_const(),
        ((e).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_31: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back(((( { temporary!(__tmp_31 = Rc::new(RefCell::new(( { (*f.borrow()) .call ( LvalueRef ::bind ( (Indirection::indirection(((b ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ))); std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_31.as_pointer() ) , ) } ) ).as_pointer() ).bind_lvalue(), ((Indirection::indirection(((b ).clone()).bind_lvalue_const())).as_pointer() ).bind_lvalue_const())
            };
        }
        PrefixIncrement::prefix_increment(((b).clone()).bind_lvalue()).as_pointer();
    }
    std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_4(__return.clone(), RvalueRef::bind(m .as_pointer() )) ;
    return;
}
pub fn kv_54(
    __return: Ptr< std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ >,
    s: std_basic_string_view_char__std_char_traits_char__,
) {
    let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
    let mut p: usize = ({
        std_basic_string_view_char__std_char_traits_char__::find_45(
            LvalueRef::bind(s.as_pointer()),
            ('=' as i8),
            0_usize,
        )
    });
    if (p == (18446744073709551615 as usize)) {
        __return .write ( <std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ >::default() ) ;
        return;
    }
    {
        temporary!(__tmp_32: Value<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<std_basic_string_view_char__std_char_traits_char__>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::constructor_6_1(__return.clone(), RvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new((Rc::new(RefCell::new((( { std_basic_string_view_char__std_char_traits_char__::substr ( LvalueRef::bind(s .as_pointer() ) , 0_usize , p , ) } ) ))), Rc::new(RefCell::new((( { std_basic_string_view_char__std_char_traits_char__::substr ( LvalueRef::bind(s .as_pointer() ) , ( p ) . wrapping_add ( 1_usize ) , (18446744073709551615 as usize ) , ) } ) )))) ))) ))
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(d, Doc::constructor_1());
    object!(
        e,
        Doc::constructor_2(RvalueRef::bind(
            ({
                Doc::add(
                    LvalueRef::bind(
                        ({
                            Doc::add(LvalueRef::bind(d.as_pointer()), {
                                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                    __v.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"a"),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })
                        })
                        .as_pointer(),
                    ),
                    ({ operator_literal_sv_33(Ptr::<i8>::from_string_literal(b"bb"), 2_usize) }),
                )
            })
            .as_pointer()
        ))
    );
    {
        {
            let mut __tmp_33 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({ Doc::str(LvalueRef::bind(e.as_pointer()), __v.as_pointer()) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_33))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        object!(a, W1::constructor_1());
        object!(b, W1::constructor_2(LvalueRef::bind(a.as_pointer())));
        object!(c, W2::constructor_1());
        {
            {
                {
                    match (
                        {
                            let mut __tmp_35 = {
                                {
                                    let __v: Value<Vec<i8>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    ({
                                        Counted_W1_::tag(
                                            LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
                                            __v.as_pointer(),
                                        )
                                    });
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_35)))
                            });
                            libcc2rs::cout()
                        },
                        {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                ({
                                    Counted_W2_::tag(
                                        LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),
                                        __v.as_pointer(),
                                    )
                                });
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        },
                    ) {
                        (__tmp_34, mut __tmp_36) => {
                            __tmp_34.with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_36)))
                            });
                        }
                    };
                    {
                        let mut __tmp_37 = { alive_50.with(|rc| *rc.borrow()) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_37)));
                    }
                };
                {
                    let mut __tmp_38 = { alive_51.with(|rc| *rc.borrow()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_38)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        {
            let mut __tmp_39 = { alive_50.with(|rc| *rc.borrow()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_39)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let is: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_40 = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"$3.25 $4.10 x")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_is = DestroyGuard::new(&is);
    let m: Value<Money> = Rc::new(RefCell::new(<Money>::default()));
    let mut t: i64 = 0_i64;
    'loop_: while !(*({
        operator_shr_52(
            LvalueRef::bind(is.as_pointer()),
            LvalueRef::bind(m.as_pointer()),
        )
    })
    .as_pointer()
    .upgrade()
    .deref())
    .is_failed()
    {
        t += { (*m.borrow()).c };
    }
    {
        match (
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((t)));
                    libcc2rs::cout()
                },
                { (*is.borrow()).is_eof() },
            ) {
                (__tmp_42, mut __tmp_43) => {
                    __tmp_42.with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
                    (__tmp_42).clone()
                }
            },
            { (*is.borrow()).is_failed() },
        ) {
            (__tmp_41, mut __tmp_44) => {
                __tmp_41.with_mut(|__v: &mut Stream| __v.put((__tmp_44)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(mut ws, (CxxVector<Vec<i8>>), |ws| {
        temporary!(__tmp_45: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (ws),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_45 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"apple")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bob")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"cat")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"alice")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bed")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                5,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_46: Value<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > = { temporary!(__tmp_47: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_48: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_46, ( { temporary!(__tmp_47 = Rc::new(RefCell::new((ws ).begin() ))); temporary!(__tmp_48 = Rc::new(RefCell::new((ws ).end() ))); group_53 ( __tmp_46.as_pointer() , ParameterObject::bind(__tmp_47.as_pointer()) , ParameterObject::bind(__tmp_48.as_pointer()) , FnPtr::<fn(LvalueRef<Const<Vec<i8> >>,) -> i8 >::new ( | s: LvalueRef<Const<Vec<i8> >>, | -> i8 { { let s = s.const_cast(); return ( index!(s, 0_usize ) .read() ) ;
} } ) , ) } ) ) } ;
        let __begin1 : Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::begin_18 ( LvalueRef::bind(field_ptr!(__range1 , __base) ) , ) } ) )) ;
        let __end1 : Value<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________true_::end_21 ( LvalueRef::bind(field_ptr!(__range1 , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_43(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_55 : Ptr< (Value<i8>, Value<CxxVector<Vec<i8>>>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                let k: Ptr<i8> = ({
                    (*__decomp_55.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let v: Ptr<CxxVector<Vec<i8>>> = ({
                    (*__decomp_55.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                {
                    {
                        let mut __tmp_49 = { (k.read()) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_49)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((':' as i8)));
                    }
                };
                {
                    temporary!(__tmp_50: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_51: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_50 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_51 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        copy_56(
                            ParameterObject::bind(__tmp_50.as_pointer()),
                            ParameterObject::bind(__tmp_51.as_pointer()),
                            {
                                let __v: Value<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::constructor_2(__v.as_pointer(), LvalueRef::bind(libcc2rs::cout() ), Ptr::<i8 >::from_string_literal(b"," ) ) ;
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                        )
                    })
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    {
        object!(r, (std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ ), |r| ( { kv_54 ( r.clone() , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"key=val" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) );
        if ({
            std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::to_bool ( LvalueRef::bind(r .as_pointer() ) , )
        }) {
            {
                temporary!(__tmp_56: Value<std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                match (match ((( { operator_shl_32 ( LvalueRef ::bind ( match ((( { operator_shl_32 ( LvalueRef ::bind ( libcc2rs::cout() ) , { ((*(( * ( { std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ :: operator_arrow_24 ( LvalueRef::bind(r .as_pointer() ) , ) } ) .upgrade().deref() ) ).0.borrow()) ).clone()  } , ) } ) ).as_pointer() ,) { (__tmp_54,) => { {__tmp_54.with_mut(|__v: &mut Stream| __v.put((( '/' as i8 ) )));(__tmp_54 ).clone()} } } ) , { ((*(( * ( { std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ :: operator_arrow_24 ( LvalueRef::bind(r .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) ).clone()  } , ) } ) ).as_pointer() , { ( { std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::has_value ( LvalueRef::bind(temporary!(__tmp_56, ( { kv_54 ( __tmp_56.as_pointer() , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"zz" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) )) , ) } )  },) { (__tmp_53, mut __tmp_55,) => { {__tmp_53.with_mut(|__v: &mut Stream| __v.put((__tmp_55 )));(__tmp_53 ).clone()} } } ,) { (__tmp_52,) => { {__tmp_52.with_mut(|__v: &mut Stream| __v.put((( '\n' as i8 ) )));} } }
            };
        }
    }
    object!(j, (Json), |j| {
        temporary!(__tmp_60: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<Box<[ Json ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_61: Value<CxxVector<Json> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<Box<[ (Value<Vec<i8>>, Value<Json>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_58: Value<CxxInitializerList<(Value<Vec<i8>>, Value<Json>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Json::constructor_9(j.clone(), ParameterObject::bind(temporary!(__tmp_57, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_11(__tmp_57.as_pointer(), ParameterObject::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_59, { ( { temporary!(__tmp_60 = Rc::new(RefCell::new(1 ))); pair_construct_57 ( __tmp_59.as_pointer().decay().offset(0) , Ptr::<i8 >::from_string_literal(b"a" ) , RvalueRef ::bind ( __tmp_60.as_pointer() ) , ) } ) ;
( { temporary!(__tmp_61, CxxVector::construct((__tmp_61.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_62, { Json::constructor_3(__tmp_62.as_pointer().decay().offset(0), true ) ;
Json::constructor_6(__tmp_62.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"x" ) ) ;
Json::constructor_2(__tmp_62.as_pointer().decay().offset(2), Ptr::<()>::null().to_any() ) ;
} ).decay() ), 3) ))).as_pointer()).bind_parameter_object(),)) ); pair_construct_58 ( __tmp_59.as_pointer().decay().offset(1) , Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef ::bind ( __tmp_61.as_pointer() ) , ) } ) ;
} ).decay() ), 2) )))) ) )) )
    });
    object!(k, Json::constructor_10(LvalueRef::bind(j.as_pointer())));
    {
        temporary!(__tmp_63: Value<Json > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_63,
                Json::constructor_4(__tmp_63.as_pointer(), 4.5_f64)
            );
            Json::copy_assign(
                LvalueRef::bind(k.as_pointer()),
                ParameterObject::bind(__tmp_63.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_64: Value<Json > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_64,
                Json::constructor_10(__tmp_64.as_pointer(), LvalueRef::bind(k.as_pointer()))
            );
            Json::copy_assign(
                LvalueRef::bind(j.as_pointer()),
                ParameterObject::bind(__tmp_64.as_pointer()),
            )
        })
    };
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        ((10_usize),)
    ));
    {
        temporary!(__tmp_65: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_65 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_66 = Rc::new(RefCell::new((v).end())));
            generate_59(
                ParameterObject::bind(__tmp_65.as_pointer()),
                ParameterObject::bind(__tmp_66.as_pointer()),
                {
                    lambda!(
                        {
                            let n: Value<i32> = Rc::new(RefCell::new(0));
                        },
                        || -> i32 {
                            return {
                                (*n.borrow_mut()) = { ((((*n.borrow()) * 3) % 7) + 1) };
                                (*n.borrow())
                            };
                        }
                    )
                },
            )
        })
    };
    {
        temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_67 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_68, {
                let __n: Value<isize> = Rc::new(RefCell::new((5_isize)));
                Addition::addition(
                    (__tmp_68.as_pointer()),
                    (temporary!(__tmp_69 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_70 = Rc::new(RefCell::new((v).end())));
            nth_element_60(
                ParameterObject::bind(__tmp_67.as_pointer()),
                ParameterObject::bind(__tmp_68.as_pointer()),
                ParameterObject::bind(__tmp_70.as_pointer()),
            )
        })
    };
    {
        {
            let mut __tmp_71 = { ((v).element((5_usize)).read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_71)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
    {
        temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_72 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_73, {
                let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                Addition::addition(
                    (__tmp_73.as_pointer()),
                    (temporary!(__tmp_74 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_75 = Rc::new(RefCell::new((v).end())));
            partial_sort_61(
                ParameterObject::bind(__tmp_72.as_pointer()),
                ParameterObject::bind(__tmp_73.as_pointer()),
                ParameterObject::bind(__tmp_75.as_pointer()),
                <std_greater_void_>::default(),
            )
        })
    };
    {
        temporary!(__tmp_83: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_84: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    match (
                        match (
                            {
                                let mut __tmp_79 = { ((v).element((0_usize)).read()) };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_79)));
                                libcc2rs::cout()
                            },
                            { ((v).element((1_usize)).read()) },
                        ) {
                            (__tmp_78, mut __tmp_80) => {
                                __tmp_78.with_mut(|__v: &mut Stream| __v.put((__tmp_80)));
                                (__tmp_78).clone()
                            }
                        },
                        { ((v).element((2_usize)).read()) },
                    ) {
                        (__tmp_77, mut __tmp_81) => {
                            __tmp_77.with_mut(|__v: &mut Stream| __v.put((__tmp_81)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        libcc2rs::cout()
                    }
                },
                {
                    ({
                        temporary!(__tmp_83 = Rc::new(RefCell::new((v).begin())));
                        temporary!(__tmp_84 = Rc::new(RefCell::new((v).end())));
                        temporary!(__tmp_85 = Rc::new(RefCell::new((v).begin())));
                        inner_product_62(
                            ParameterObject::bind(__tmp_83.as_pointer()),
                            ParameterObject::bind(__tmp_84.as_pointer()),
                            ParameterObject::bind(__tmp_85.as_pointer()),
                            0,
                        )
                    })
                },
            ) {
                (__tmp_76, mut __tmp_82) => {
                    __tmp_76.with_mut(|__v: &mut Stream| __v.put((__tmp_82)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"Hello, World")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_86: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_87: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_86 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))))
                );
                temporary!(
                    __tmp_87 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (s.decay()).to_last()
                    )))
                );
                temporary!(
                    __tmp_88 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))))
                );
                transform_63(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_86.as_pointer()),
                    ParameterObject::bind(__tmp_87.as_pointer()),
                    ParameterObject::bind(__tmp_88.as_pointer()),
                    FnPtr::<fn(u8) -> i32>::new(|mut c: u8| -> i32 {
                        {
                            return {
                                let mut __tmp_89 = { (c as i32) };
                                if (0..=255).contains(&(__tmp_89)) {
                                    ((__tmp_89) as u8).to_ascii_uppercase() as i32
                                } else {
                                    (__tmp_89)
                                }
                            };
                        }
                    }),
                )
            });
        }
    };
    {
        temporary!(__tmp_90: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_92: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_91: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_93: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_90 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))))
                );
                temporary!(__tmp_91, {
                    let __n: Value<isize> = Rc::new(RefCell::new((7_isize)));
                    Addition::addition(
                        (__tmp_91.as_pointer()),
                        (temporary!(
                            __tmp_92 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(
                    __tmp_93 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (s.decay()).to_last()
                    )))
                );
                rotate_64(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_90.as_pointer()),
                    ParameterObject::bind(__tmp_91.as_pointer()),
                    ParameterObject::bind(__tmp_93.as_pointer()),
                )
            });
        }
    };
    {
        temporary!(__tmp_96: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*s.borrow())))));
                    libcc2rs::cout()
                },
                {
                    (({
                        temporary!(
                            __tmp_96 =
                                Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))))
                        );
                        temporary!(
                            __tmp_97 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (s.decay()).to_last()
                            )))
                        );
                        count_if_65(
                            ParameterObject::bind(__tmp_96.as_pointer()),
                            ParameterObject::bind(__tmp_97.as_pointer()),
                            FnPtr::<fn(i8) -> bool>::new(|mut c: i8| -> bool {
                                {
                                    return ((c as i32) == (('L' as i8) as i32));
                                }
                            }),
                        )
                    }) as i64)
                },
            ) {
                (__tmp_94, mut __tmp_95) => {
                    __tmp_94.with_mut(|__v: &mut Stream| __v.put((__tmp_95)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn count_if_65(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    pred: FnPtr<fn(i8) -> bool>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(i8) -> bool>> = Rc::new(RefCell::new(pred));
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                (*pred.borrow()).call(
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()),
                )
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}pub fn copy_56 ( first : ParameterObject<RandomAccessIterator<Vec<i8>> > , last : ParameterObject<RandomAccessIterator<Vec<i8>> > , out : std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ , ) -> std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__{
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out : Value<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ >  = Rc::new(RefCell::new(out)) ;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind((( { std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn copy_n_47(mut first: Ptr<i8>, mut n: u64, mut out: Ptr<i8>) -> Ptr<i8> {
    {
        let mut i: u64 = 0_u64;
        'loop_: while (i < n) {
            'for_body: {
                out.write((first.read()));
                out.prefix_inc();
                first.prefix_inc();
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub fn iter_swap_66(
    a: ParameterObject<RandomAccessIterator<i8>>,
    b: ParameterObject<RandomAccessIterator<i8>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn iter_swap_67(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn transform_63(
    __return: Ptr<RandomAccessIterator<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    out: ParameterObject<RandomAccessIterator<i8>>,
    op: FnPtr<fn(u8) -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<FnPtr<fn(u8) -> i32>> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = (({
                (*op.borrow()).call(
                    (((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()) as u8),
                )
            }) as i8);
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn generate_59(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    gen_: FnPtr<fn() -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let gen_: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(gen_));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = ({ (*gen_.borrow()).call() });
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn rotate_64(
    __return: Ptr<RandomAccessIterator<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    middle: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((middle).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal(
        ((middle).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(write, (RandomAccessIterator<i8>), |write| {
        Constructor::construct((write.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    object!(next_read, (RandomAccessIterator<i8>), |next_read| {
        Constructor::construct(
            (next_read.clone()),
            (((first).clone()).bind_lvalue_const(),),
        )
    });
    {
        object!(read, (RandomAccessIterator<i8>), |read| {
            Constructor::construct((read.clone()), (((middle).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (read.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (write.as_pointer()).bind_lvalue_const(),
                    (next_read.as_pointer()).bind_lvalue_const(),
                ) {
                    CopyAssignable::copy_assign(
                        (next_read.as_pointer()).bind_lvalue(),
                        (read.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                {
                    temporary!(__tmp_98: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_99: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_98,
                            Constructor::construct(
                                (__tmp_98.as_pointer()),
                                ((write.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_99,
                            Constructor::construct(
                                (__tmp_99.as_pointer()),
                                ((read.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_66(
                            ParameterObject::bind(__tmp_98.as_pointer()),
                            ParameterObject::bind(__tmp_99.as_pointer()),
                        )
                    })
                };
                PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue()).as_pointer();
            }
            PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_100: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_102: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_100,
                    Constructor::construct(
                        (__tmp_100.as_pointer()),
                        ((write.as_pointer()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_101,
                    Constructor::construct(
                        (__tmp_101.as_pointer()),
                        ((next_read.as_pointer()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_102,
                    Constructor::construct(
                        (__tmp_102.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                rotate_64(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_100.as_pointer()),
                    ParameterObject::bind(__tmp_101.as_pointer()),
                    ParameterObject::bind(__tmp_102.as_pointer()),
                )
            });
        }
    };
    Constructor::construct((__return.clone()), ((write.as_pointer()).bind_rvalue(),));
    return;
}
pub fn sift_down_68(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
    comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let comp: Value<std_greater_void_> = Rc::new(RefCell::new(comp));
    'loop_: while true {
        let mut child: i64 = ((2_i64 * parent) + 1_i64);
        if (child >= n) {
            return;
        }
        if ((child + 1_i64) < n)
            && ({
                std_greater_void_::operator_call_1_int_ref_int_ref(
                    LvalueRef::bind(comp.as_pointer()),
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new(((child + 1_i64) as isize)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            std_greater_void_::operator_call_1_int_ref_int_ref(
                LvalueRef::bind(comp.as_pointer()),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        }) {
            return;
        }
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub fn pop_heap_69(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } - 1_isize);
    if (n > 0_isize) {
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((0_isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((n)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_103: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_103,
                    Constructor::construct(
                        (__tmp_103.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                sift_down_68(
                    ParameterObject::bind(__tmp_103.as_pointer()),
                    ((n - n) as i64),
                    (n as i64),
                    comp,
                )
            })
        };
    }
}
pub fn make_heap_70(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = (n / 2_isize);
        'loop_: while (i > 0_isize) {
            i.prefix_dec();
            {
                temporary!(__tmp_104: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_104,
                        Constructor::construct(
                            (__tmp_104.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    sift_down_68(
                        ParameterObject::bind(__tmp_104.as_pointer()),
                        (i as i64),
                        (n as i64),
                        comp,
                    )
                })
            };
        }
    }
}
pub fn sort_heap_71(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_105: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_106: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_105,
                        Constructor::construct(
                            (__tmp_105.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_106,
                        Constructor::construct(
                            (__tmp_106.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_69(
                        ParameterObject::bind(__tmp_105.as_pointer()),
                        ParameterObject::bind(__tmp_106.as_pointer()),
                        comp,
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn partial_sort_61(
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    let comp: Value<std_greater_void_> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_107: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_107,
                Constructor::construct(
                    (__tmp_107.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_108,
                Constructor::construct(
                    (__tmp_108.as_pointer()),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            make_heap_70(
                ParameterObject::bind(__tmp_107.as_pointer()),
                ParameterObject::bind(__tmp_108.as_pointer()),
                { (*comp.borrow()) },
            )
        })
    };
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it.clone()), (((middle).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    std_greater_void_::operator_call_1_int_ref_int_ref(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    {
                        temporary!(__tmp_109: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_110: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            temporary!(
                                __tmp_109,
                                Constructor::construct(
                                    (__tmp_109.as_pointer()),
                                    ((it.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_110,
                                Constructor::construct(
                                    (__tmp_110.as_pointer()),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_67(
                                ParameterObject::bind(__tmp_109.as_pointer()),
                                ParameterObject::bind(__tmp_110.as_pointer()),
                            )
                        })
                    };
                    {
                        temporary!(__tmp_111: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            temporary!(
                                __tmp_111,
                                Constructor::construct(
                                    (__tmp_111.as_pointer()),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            sift_down_68(
                                ParameterObject::bind(__tmp_111.as_pointer()),
                                (({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((middle).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64),
                                (({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((first).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64),
                                { (*comp.borrow()) },
                            )
                        })
                    };
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_112: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_113: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_112,
                Constructor::construct(
                    (__tmp_112.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_113,
                Constructor::construct(
                    (__tmp_113.as_pointer()),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            sort_heap_71(
                ParameterObject::bind(__tmp_112.as_pointer()),
                ParameterObject::bind(__tmp_113.as_pointer()),
                { (*comp.borrow()) },
            )
        })
    };
}
pub fn nth_element_60(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let nth = nth.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_114: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_115: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_114,
                Constructor::construct(
                    (__tmp_114.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_115,
                Constructor::construct(
                    (__tmp_115.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
}
pub fn accumulate_49(
    __return: Ptr<Vec<i8>>,
    first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    init: ParameterObject<Vec<i8>>,
    op: FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
) {
    let init = init.as_pointer();
    let first : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >  = Rc::new(RefCell::new(last)) ;
    let op: Value<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> =
        Rc::new(RefCell::new(op));
    'loop_: while !({
        operator_eq_35(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                temporary!(__tmp_117: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_116: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_116, ( { temporary!(__tmp_117 = Rc::new(RefCell::new(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ))); (*op.borrow()) .call ( __tmp_116.as_pointer() , ParameterObject::bind(__tmp_117.as_pointer()) , LvalueRef ::bind ( (( { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
        }
        std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
pub fn inner_product_62(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) -> i32 {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            init = (init
                + (((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    * ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read())));
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn pair_construct_57(
    __return: Ptr<(Value<Vec<i8>>, Value<Json>)>,
    first: Ptr<i8>,
    second: RvalueRef<i32>,
) {
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
            let mut __bytes = (first).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        Json::constructor_5(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            (second.read()),
        );
    };
    return;
}
pub fn pair_construct_58(
    __return: Ptr<(Value<Vec<i8>>, Value<Json>)>,
    first: Ptr<i8>,
    second: RvalueRef<CxxVector<Json>>,
) {
    let second = second.as_pointer();
    {
        temporary!(__tmp_118: Value<CxxVector<Json> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
                let mut __bytes = (first).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            Json::constructor_8(
                (__return.clone()).with(|__p| __p.1.as_pointer()),
                ParameterObject::bind(temporary!(
                    __tmp_118,
                    CxxVector::construct(
                        (__tmp_118.as_pointer()),
                        (((second).clone()).bind_rvalue(),)
                    )
                )),
            );
        }
    };
    return;
}
pub fn literal_s_48(__return: Ptr<Vec<i8>>, mut chars: Ptr<i8>, mut n: usize) {
    __return.write({
        let mut __v = Vec::with_capacity((n) + 1);
        (chars).with_slice((n), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_34(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_119 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let mut __tmp_120 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let mut __v = Vec::with_capacity((__tmp_120) + 1);
        (__tmp_119).with_slice((__tmp_120), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn char_traits_eq_29(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_lt_28(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (((a.read()) as u8) as i32) } < { (((b.read()) as u8) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_basic_string_view_char__std_char_traits_char__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(({ operator_eq_30(a.read(), b.read()) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_basic_string_view_char__std_char_traits_char__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(({ operator_cmp_31(a.read(), b.read()) })));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<Json>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<Json>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type IndirectionResult = LvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<i8>, Value<CxxVector<Vec<i8>>>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<Vec<i8> >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<Vec<i8> >> { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Json {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Json::constructor_10(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Json {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Json::constructor_11(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_basic_string_view_char__std_char_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::copy_assign is never defined") } }
impl MoveAssignable for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = npos_27.with(|_| ());
    let _ = alive_50.with(|_| ());
    let _ = alive_51.with(|_| ());
}
