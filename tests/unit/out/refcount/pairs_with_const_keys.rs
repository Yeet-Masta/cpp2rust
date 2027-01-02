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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false__ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true__ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<Const<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<K>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<K>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<K>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<K>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<K>,
        rest: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
        K::constructor_3(field_ptr!(this, element), RvalueRef::bind((first).clone()));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___,
    #[offset(8)]
    #[byte_size(4)]
    pub element: K,
}
impl std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        K::constructor_2(
            field_ptr!(this, element),
            LvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
}
impl std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, element),
            RvalueRef::bind((first).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, element),
            RvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_0(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<Const<K>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<K>,
        values_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_const_K__std_unique_ptr_int___unusable {}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements:
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___,
}
impl std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
pub fn get_2(
    t: LvalueRef<std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<Const<K>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_0(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_3(
    t: LvalueRef<std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_1(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<K>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>
{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>
{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_2(__p.clone(), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    args: RvalueRef<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>
{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    args: RvalueRef<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>
{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_4(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
    args: LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<K>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>
{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<K>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    args: RvalueRef<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>
{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____,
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
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>,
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
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____,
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
pub fn __cpp2rust_copied_15(
    __return: Ptr<
        CxxAllocator<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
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
pub fn __cpp2rust_copied_16(
    __return: Ptr<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_17(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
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
pub fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_19(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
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
pub fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_23(
    allocator: LvalueRef<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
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
pub struct std_equal_to_K_ {}
impl std_equal_to_K_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<K>>,
        b: LvalueRef<Const<K>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { K::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_K_ {}
impl std_less_K_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<K>>,
        b: LvalueRef<Const<K>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { K::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___ {}
impl std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___ {
    pub fn key(
        value: LvalueRef<
            Const<(
                Value<K>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    ) -> LvalueRef<Const<K>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_K__std_basic_string_char__ {}
impl std___cpp2rust_key_of_map_K__std_basic_string_char__ {
    pub fn key(value: LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>) -> LvalueRef<Const<K>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<
        std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____,
    >,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<
        CxxAllocator<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<K>, Value<Vec<i8>>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<
        std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____,
    >,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<
        CxxAllocator<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut node: Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , allocator: LvalueRef<Const<CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, ) { let allocator = allocator.const_cast(); field!(this, __node_).write((node ).clone() ); field!(this, __allocator_).write(Ptr::alloc( Default::default() ) ); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)>>::null() ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( field!(this , __node_).cloned() ).is_null() ;
} pub fn value ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(field!(this , __node_).cloned() , value) ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} pub fn __release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>::null() ) ;
return node ;
} pub fn key_10_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<K > { let this = this.const_cast(); return LvalueRef ::bind ( ((*field!(this , __node_).cloned() .upgrade().deref()) . value ).0 .as_pointer() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : <std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            pair_construct_24(
                field_ptr!(this, value),
                RvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_1_4(
        this: Ptr<Self>,
        args: RvalueRef<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<K>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            K::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                RvalueRef::bind((key).clone()),
            );
            std_unique_ptr_int__std_default_delete_int__::construct_1(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
            );
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    ),
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<K>, Value<Vec<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<K>, Value<Vec<i8>>),
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        Constructor::construct(
            field_ptr!(this, value),
            ((field_ptr!(_a0, value)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_tree_next_26(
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
pub fn __cpp2rust_tree_previous_27(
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
pub fn __cpp2rust_tree_replace_28(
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
pub fn __cpp2rust_tree_rotate_left_29(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_28((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_30(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_28((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_31(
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
                    __cpp2rust_tree_rotate_left_29((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_30((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_30((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_29((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_26 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_26 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<Const<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<K>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_26(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_26(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (Value<K>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<K>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<(Value<K>, Value<Vec<i8>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (Value<K>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<K>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_32(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_33(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_34(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_K_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
}
impl std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_K_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , value: RvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<K >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__lower_bound_81_struct_K ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_34 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<K >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_27 ( (parent ).clone() , ) }   ;
} return if   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_31 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ =   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , ) }   ;
link = (left ).clone() ;
} } pub fn insert_39_struct_std_pair_struct_K__class_std_unique_ptr_int____0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , value: RvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) { let this = this.as_pointer(); let value = value.as_pointer();   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() ,   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
return ;
;
} pub fn emplace_45_int_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , args_0: RvalueRef<i32 >, args_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer();   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() ,   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_int_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   , ) }   ;
return ;
;
} fn __new_77_struct_std___cpp2rust_mapped_struct_K ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<K >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_int_class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_K ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl MoveAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_K_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<K>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<K>, Value<Vec<i8>>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_K_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::insert_43_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_16 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>, Value<bool>) > , value: LvalueRef<Const<(Value<K>, Value<Vec<i8>>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ , value: LvalueRef<Const<(Value<K>, Value<Vec<i8>>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_3: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_3,   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_3.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<K >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__lower_bound_81_struct_K ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_33 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__new_77_struct_std_pair_const_struct_K__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<K >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_27 ( (parent ).clone() , ) }   ;
} return if   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_31 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ =   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_6,   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<K>, Value<Vec<i8>>) > , mut last : Ptr< (Value<K>, Value<Vec<i8>>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_77_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<K>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_K__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<K>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_K ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_K__std_unique_ptr_int___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_K_,
}
impl std_map_K__std_unique_ptr_int___value_compare {}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ , }
impl std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<K >, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( *( *temporary!(__tmp_9,   { std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<K >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_struct_K ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_struct_K ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<K >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_10: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_10 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_struct_K ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_K__std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_K_,
}
impl std_map_K__std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ , }
impl std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<K>, Value<Vec<i8>>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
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
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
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
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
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
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {}
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: RvalueRef<(
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<K>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            K::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                RvalueRef::bind((key).clone()),
            );
            std_unique_ptr_int__std_default_delete_int__::construct_1(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
            );
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(16)]
    pub value: (
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    ),
}
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_next_bucket_count_35(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_36.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_37.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_37.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<Const<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<Const<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_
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
    hash_: H,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_K_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
}
impl std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<H >>, equal: LvalueRef<Const<std_equal_to_K_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn extract_55 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ > , key: LvalueRef<Const<K >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::find_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_11: Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_11 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_24 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_38 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_2(__return.clone(),   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__detach ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , ) }   , LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn insert_56 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ > , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let this = this.as_pointer(); let node = node.as_pointer(); { if   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::empty ( LvalueRef::bind((node ).clone()) , ) }   { __return .write ( std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : ( { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_24 ( LvalueRef::bind(this.clone()) , ) } ) , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} let mut code : usize =   { H :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > =   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() { { std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(field_ptr!(__return.clone(), position), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
(field_ptr!(__return.clone(), inserted)).write(false ) ;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(field_ptr!(__return.clone(), node), RvalueRef::bind((node ).clone() )) ;
} ;
return ;
;
} } __return .write ( std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : ( { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::__release ( LvalueRef::bind((node ).clone()) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) } ) , inserted : true , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn find_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<K >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), (  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { H :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.as_pointer(); let mut bucket : usize =   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > =   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ;
;
;
'loop_: while  { field!(previous , next).cloned()  } != { (link ).clone() }  { previous = field!(previous , next).cloned() ;
} let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) {   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) }   } else { bucket } ;
;
;
if   next_bucket != bucket   { elem!(field!(this , buckets_).cloned() , next_bucket ) .write( (previous ).clone() ) ;
} if (  { (previous ).clone() } == {   elem!(field!(this , buckets_).cloned() , bucket ) .read()    }  ) && (   ( ( next ).is_null() ) || (   next_bucket != bucket   )   ) { elem!(field!(this , buckets_).cloned() , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_12: Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_12 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_39 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<K >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_35 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > , ) { let this = this.as_pointer(); let mut code : usize =   { H :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > =   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_struct_K ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<K >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_struct_K ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_K_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl MoveAssignable for std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_36: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_37: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ , }
impl std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_13: Value<H > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_14: Value<std_equal_to_K_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<CxxAllocator<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(<H >::default() ))) ), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(<std_equal_to_K_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<K >, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize =   { H :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ > =   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ( node ).is_null() { { temporary!(__tmp_16: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node =   { temporary!(__tmp_16 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_struct_K ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   } ;
  { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }   ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct K {
    #[offset(0)]
    pub k: i32,
}
impl K {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<K>>) {
        let o = o.const_cast();
        field!(this, k).write(field!(o, k).read());
        (*copies_40.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<K>) {
        let o = o.as_pointer();
        field!(this, k).write(field!(o, k).read());
        field!(o, k).write(-1_i32);
        (*moves_41.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<K>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, k).read() } == { field!(o, k).read() };
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<K>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, k).read() } < { field!(o, k).read() };
    }
}
impl CopyAssignable for K {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<K>>) -> LvalueRef<K> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, k).write(field!(o, k).read());
        (*copies_40.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for K {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<K>) -> LvalueRef<K> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, k).write(field!(o, k).read());
        field!(o, k).write(-2_i32);
        (*moves_41.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
thread_local!(
    pub static copies_40: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static moves_41: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct H {}
impl H {
    pub fn operator_call(this: LvalueRef<Const<Self>>, k: LvalueRef<Const<K>>) -> usize {
        let this = this.const_cast();
        let k = k.const_cast();
        return field!(k, k).read() as usize;
    }
}
pub fn report_42(mut what: Ptr<i8>) {
    printf!(
        b"%s: %d copies %d moves\n",
        (what).clone(),
        copies_40.with(|rc| *rc.borrow()),
        moves_41.with(|rc| *rc.borrow())
    );
    copies_40.with(|rc| {
        *rc.borrow_mut() = {
            moves_41.with(|rc| *rc.borrow_mut() = 0);
            moves_41.with(|rc| *rc.borrow())
        }
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        a,
        (
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>
        ),
        |a| {
            temporary!(__tmp_17: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_18: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_17, K::constructor_1(__tmp_17.as_pointer(), 1));
                temporary!(
                    __tmp_18,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        __tmp_18.as_pointer(),
                        Ptr::alloc(4)
                    )
                );
                pair_construct_43(
                    a.clone(),
                    RvalueRef::bind(__tmp_17.as_pointer()),
                    RvalueRef::bind(__tmp_18.as_pointer()),
                )
            }
        }
    );
    {
        report_42(Ptr::<i8>::from_string_literal(b"make"))
    };
    object!(
        b,
        (
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>
        ),
        |b| move_keyed_pair(b.clone(), (a.as_pointer()).bind_rvalue())
    );
    printf!(
        b"%d %d %d\n",
        { (*(*a.borrow()).0.borrow()).k },
        { (*(*b.borrow()).0.borrow()).k },
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*b.borrow()).1.as_pointer()
            }))
        })
        .as_pointer()
        .read()
    );
    {
        report_42(Ptr::<i8>::from_string_literal(b"move"))
    };
    object!(m, std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_1());
    {
        temporary!(__tmp_19: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_19,
                std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                    __tmp_19.as_pointer(),
                    Ptr::alloc(5)
                )
            );
            assign!(*(  { let __object = m .as_pointer() ; temporary!(__tmp_20, K::constructor_1(__tmp_20.as_pointer(), 3 ) ); std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , ) }   ).as_pointer()  = RvalueRef(__tmp_19))
        }
    };
    {
        report_42(Ptr::<i8>::from_string_literal(b"index"))
    };
    {
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __object = field_ptr!(m.as_pointer(), __base);
                temporary!(__tmp_21 = Rc::new(RefCell::new(4)));
                temporary!(
                    __tmp_22,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        __tmp_22.as_pointer(),
                        Ptr::alloc(6)
                    )
                );
                std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::emplace_45_int_class_std_unique_ptr_int_ ( LvalueRef::bind(__object) , __v.as_pointer() , RvalueRef ::bind ( __tmp_21.as_pointer() ) , RvalueRef ::bind ( __tmp_22.as_pointer() ) , )
            };
        }
    };
    {
        let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::insert_38 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( b .as_pointer() ) , )
        };
    };
    {
        temporary!(__tmp_24: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __object = field_ptr!(m.as_pointer(), __base);
                temporary!(__tmp_23, {
                    temporary!(__tmp_24, K::constructor_1(__tmp_24.as_pointer(), 9));
                    temporary!(
                        __tmp_25,
                        std_unique_ptr_int__std_default_delete_int__::construct_1(
                            __tmp_25.as_pointer()
                        )
                    );
                    make_pair_44(
                        __tmp_23.as_pointer(),
                        RvalueRef::bind(__tmp_24.as_pointer()),
                        RvalueRef::bind(__tmp_25.as_pointer()),
                    )
                });
                std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::insert_39_struct_std_pair_struct_K__class_std_unique_ptr_int____0 ( LvalueRef::bind(__object) , __v.as_pointer() , RvalueRef ::bind ( __tmp_23.as_pointer() ) , )
            };
        }
    };
    {
        report_42(Ptr::<i8>::from_string_literal(b"insert"))
    };
    object!(
        c,
        (
            Value<K>,
            Value<std_unique_ptr_int__std_default_delete_int__>
        ),
        |c| {
            temporary!(__tmp_26: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            move_keyed_pair( c.clone() , ((  { std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )))) , ) }   ).as_pointer() ).bind_rvalue())
        }
    );
    printf!(
        b"%d %d %zu\n",
        { (*(*c.borrow()).0.borrow()).k },
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*c.borrow()).1.as_pointer()
            }))
        })
        .as_pointer()
        .read(),
        {
            std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
        }
    );
    {
        report_42(Ptr::<i8>::from_string_literal(b"convert"))
    };
    object!(names,  std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____  , |names| { temporary!(__tmp_29: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_30: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_28: Value<Box<[ (Value<K>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_27: Value<CxxInitializerList<(Value<K>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____::constructor_11(names.clone(), ParameterObject::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_28, {   { temporary!(__tmp_29, K::constructor_1(__tmp_29.as_pointer(), 1 ) ); pair_construct_45 ( __tmp_28.as_pointer().decay().offset(0) , RvalueRef ::bind ( __tmp_29.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"one" ) , ) }   ;
  { temporary!(__tmp_30, K::constructor_1(__tmp_30.as_pointer(), 2 ) ); pair_construct_45 ( __tmp_28.as_pointer().decay().offset(1) , RvalueRef ::bind ( __tmp_30.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"two" ) , ) }   ;
} ).decay()  , 2) )))) )  });
    copies_40.with(|rc| {
        *rc.borrow_mut() = {
            moves_41.with(|rc| *rc.borrow_mut() = 0);
            moves_41.with(|rc| *rc.borrow())
        }
    });
    object!(d, (Value<K>, Value<Vec<i8>>), |d| {
        temporary!(__tmp_31: Value<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct( d.clone() , (((  { std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(field_ptr!(names .as_pointer() , __base) ) , ) }   )))) , ) }   ).as_pointer() ).bind_lvalue_const(),))
    });
    object!(e, (Value<K>, Value<Vec<i8>>), |e| Constructor::construct(
        e.clone(),
        ((d.as_pointer()).bind_lvalue_const(),)
    ));
    object!(f, (Value<K>, Value<Vec<i8>>), |f| Constructor::construct(
        f.clone(),
        ((d.as_pointer()).bind_rvalue(),)
    ));
    object!(g, (Value<K>, Value<Vec<i8>>), |g| Constructor::construct(
        g.clone(),
        ((f.as_pointer()).bind_lvalue_const(),)
    ));
    object!(h, (Value<K>, Value<Vec<i8>>), |h| Constructor::construct(
        h.clone(),
        ((g.as_pointer()).bind_lvalue_const(),)
    ));
    printf!(
        b"%d %s %d %s %d\n",
        { (*(*d.borrow()).0.borrow()).k },
        { (*e.borrow()).1.decay() },
        { (*(*f.borrow()).0.borrow()).k },
        { (*h.borrow()).1.decay() },
        { (*(*g.borrow()).0.borrow()).k }
    );
    {
        report_42(Ptr::<i8>::from_string_literal(b"names"))
    };
    object!(mut v, CxxVector<(Value<K>, Value<Vec<i8>>)>, |v| {
        CxxVector::construct_range( v , ((Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(field_ptr!(names .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(field_ptr!(names .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object(), ())
    });
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_32 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_33 = Rc::new(RefCell::new((v).end())));
            sort_46(
                ParameterObject::bind(__tmp_32.as_pointer()),
                ParameterObject::bind(__tmp_33.as_pointer()),
                lambda!(Generic, {}, |x: LvalueRef<
                    Const<(Value<K>, Value<Vec<i8>>)>,
                >,
                                      y: LvalueRef<
                    Const<(Value<K>, Value<Vec<i8>>)>,
                >|
                 -> bool {
                    let x = x.const_cast();
                    let y = y.const_cast();
                    return {
                        K::operator_lt(
                            LvalueRef::bind({ (*y.upgrade().deref()).0.as_pointer() }),
                            LvalueRef::bind({ (*x.upgrade().deref()).0.as_pointer() }),
                        )
                    };
                }),
            )
        }
    };
    printf!(
        b"%d %s\n",
        { (*(*(v).element(0_usize).upgrade().deref()).0.borrow()).k },
        { (*(v).element(0_usize).upgrade().deref()).1.decay() }
    );
    object!(
        t,
        std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___,
        |t| {
            temporary!(__tmp_34: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_35: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___::constructor_3_1(
                t.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_34,
                    K::constructor_1(__tmp_34.as_pointer(), 5)
                )),
                RvalueRef::bind(temporary!(
                    __tmp_35,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        __tmp_35.as_pointer(),
                        Ptr::alloc(7)
                    )
                )),
            )
        }
    );
    copies_40.with(|rc| {
        *rc.borrow_mut() = {
            moves_41.with(|rc| *rc.borrow_mut() = 0);
            moves_41.with(|rc| *rc.borrow())
        }
    });
    object!(
        u,
        std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___::constructor_5(
            RvalueRef::bind(t.as_pointer())
        )
    );
    printf!(
        b"%d %d %d\n",
        field!(
            ({ get_2(LvalueRef::bind(u.as_pointer()),) }).const_cast(),
            k
        )
        .read(),
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                ({ get_3(LvalueRef::bind(u.as_pointer())) }).as_pointer(),
            ))
        })
        .as_pointer()
        .read(),
        field!(
            ({ get_2(LvalueRef::bind(t.as_pointer()),) }).const_cast(),
            k
        )
        .read()
    );
    {
        report_42(Ptr::<i8>::from_string_literal(b"tuple"))
    };
    object!(n, std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_1());
    {
        temporary!(__tmp_36: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_36,
                std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                    __tmp_36.as_pointer(),
                    Ptr::alloc(1)
                )
            );
            assign!(*(  { let __object = n .as_pointer() ; temporary!(__tmp_37, K::constructor_1(__tmp_37.as_pointer(), 1 ) ); std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_37.as_pointer() ) , ) }   ).as_pointer()  = RvalueRef(__tmp_36))
        }
    };
    object!(node,  std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  , |node| { temporary!(__tmp_38: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(n .as_pointer() , __base) ; temporary!(__tmp_38, K::constructor_1(__tmp_38.as_pointer(), 1 ) ); std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::extract_55 ( LvalueRef::bind(__object) , node.clone() , LvalueRef ::bind ( __tmp_38.as_pointer() ) , ) }    });
    field!((  { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::key_10_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(node .as_pointer() ) , ) }   ).as_pointer(), k) .write( 2 ) ;
    {
        temporary!(__tmp_39: Value<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_39, {
                std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::insert_56 ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , __tmp_39.as_pointer() , RvalueRef ::bind ( node .as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_40: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" ,  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((  { let __object = n .as_pointer() ; temporary!(__tmp_40, K::constructor_1(__tmp_40.as_pointer(), 2 ) ); std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_40.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer().read()  )
    };
    0
}
pub fn make_pair_44(
    __return: Ptr<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
    x: RvalueRef<K>,
    y: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let x = x.as_pointer();
    let y = y.as_pointer();
    {
        {
            pair_construct_47(
                __return.clone(),
                RvalueRef::bind((x).clone()),
                RvalueRef::bind((y).clone()),
            )
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn sort_46(
    first: ParameterObject<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_41: Value<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_41,
                Constructor::construct(
                    __tmp_41.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_42,
                Constructor::construct(
                    __tmp_42.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_48(
                ParameterObject::bind(__tmp_41.as_pointer()),
                ParameterObject::bind(__tmp_42.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn stable_sort_generic_48(
    first: ParameterObject<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_43: Value<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<(Value<K>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_43,
                Constructor::construct(
                    __tmp_43.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_44,
                Constructor::construct(
                    __tmp_44.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<Generic>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>,
                 b: LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>|
                 -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .spec::<fn(
                                LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>,
                                LvalueRef<Const<(Value<K>, Value<Vec<i8>>)>>,
                            ) -> bool>(0)
                            .call(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn allocator_allocate_49(
    self_: LvalueRef<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<K>, Value<Vec<i8>>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<K>, Value<Vec<i8>>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_50(
    _a0: LvalueRef<Const<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_construct_51(
    _a0: LvalueRef<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<K>, Value<Vec<i8>>)>,
    args: LvalueRef<(Value<K>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<K>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_52(
    _a0: LvalueRef<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<K>, Value<Vec<i8>>)>,
    args: RvalueRef<(Value<K>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<K>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_destroy_53(
    _a0: LvalueRef<CxxAllocator<(Value<K>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<K>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn pair_construct_24(
    __return: Ptr<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
    first: RvalueRef<i32>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        K::constructor_1(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            first.read(),
        );
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
pub fn pair_construct_43(
    __return: Ptr<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
    first: RvalueRef<K>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        K::constructor_3(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
pub fn pair_construct_45(
    __return: Ptr<(Value<K>, Value<Vec<i8>>)>,
    first: RvalueRef<K>,
    second: Ptr<i8>,
) {
    let first = first.as_pointer();
    {
        K::constructor_3(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write({
            let mut __bytes = (second).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    };
    return;
}
pub fn pair_construct_47(
    __return: Ptr<(
        Value<K>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
    first: RvalueRef<K>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        K::constructor_3(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
impl Constructor<(RvalueRef<Self>,)> for K {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        K::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for K {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        K::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type IndirectionResult = LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(Value<K>, Value<Vec<i8>>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<K>, Value<Vec<i8>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type IndirectionResult = LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<K>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for H {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_K_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_32(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_ne_33(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl CopyAssignable for std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::copy_assign is never defined") } }
impl CopyAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::copy_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = copies_40.with(|_| ());
    let _ = moves_41.with(|_| ());
}
