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
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i32>>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        let value = value.const_cast();
        CxxVector::push_back(
            (field!(this, container_).cloned()).bind_lvalue(),
            value.read(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind((container).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i8>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i8>>) {
        let base = base.as_pointer();
        Constructor::construct(
            field_ptr!(this, base_),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        Constructor::construct(
            __return.clone(),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i8> {
        let this = this.const_cast();
        object!(position, RandomAccessIterator<i8>, |position| {
            Constructor::construct(
                position.clone(),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > {
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___
{
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_char__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_char__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_char__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_char__false__ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_char__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_char__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_char__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_char__true__ {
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
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_pointer();
        Constructor::construct(
            field_ptr!(this, base_),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        Constructor::construct(
            __return.clone(),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        object!(position, RandomAccessIterator<i32>, |position| {
            Constructor::construct(
                position.clone(),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).as_pointer(),
        );
    }    pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_ne_2(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_2,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_3,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_sub_3(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_5.as_pointer() , )
            }),
            temporary!(__tmp_7, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_7.as_pointer() , )
            }),
        ) {
            (__tmp_4, __tmp_6) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_4).clone()).bind_lvalue_const(),
                    ((__tmp_6).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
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
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
    args: LvalueRef<Const<(Value<i8>, Value<i8>)>>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_char__char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_char__char__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_char__char__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    args: LvalueRef<Const<i8>>,
) -> Ptr<i8> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args_1: RvalueRef<u64>,
    args_2: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
    args: LvalueRef<(Value<i8>, Value<i8>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_char__char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_char__char__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_char__char__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
    args: RvalueRef<(Value<i8>, Value<i8>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_char__char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_char__char__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_char__char__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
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
pub fn __cpp2rust_new_node_14(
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
pub fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    args: RvalueRef<i8>,
) -> Ptr<i8> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    args: LvalueRef<Const<i8>>,
) -> Ptr<i8> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_5(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_20(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_9(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_21(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_10(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_22(
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    args: RvalueRef<i8>,
) -> Ptr<i8> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_18(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_23(allocator: LvalueRef<Const<CxxAllocator<i8>>>, mut object: Ptr<i8>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_char__char__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_25(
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
pub fn __cpp2rust_delete_26(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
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
pub fn __cpp2rust_delete_27(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_28(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_29(
    __return: Ptr<CxxAllocator<(Value<i8>, Value<i8>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_30(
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
pub fn __cpp2rust_copied_31(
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
pub fn __cpp2rust_copied_32(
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
pub fn __cpp2rust_copied_33(
    __return: Ptr<CxxAllocator<i8>>,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_34(
    a: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_35(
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
pub fn __cpp2rust_same_allocator_36(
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
pub fn __cpp2rust_same_allocator_37(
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
pub fn __cpp2rust_same_allocator_38(
    a: LvalueRef<Const<CxxAllocator<i8>>>,
    b: LvalueRef<Const<CxxAllocator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_39(
    a: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_40(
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
pub fn __cpp2rust_takes_memory_41(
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
pub fn __cpp2rust_takes_memory_42(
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
pub fn __cpp2rust_takes_memory_43(
    a: LvalueRef<Const<CxxAllocator<i8>>>,
    b: LvalueRef<Const<CxxAllocator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_44(
    allocator: LvalueRef<CxxAllocator<(Value<i8>, Value<i8>)>>,
    other: LvalueRef<CxxAllocator<(Value<i8>, Value<i8>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_45(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_46(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_47(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_48(
    allocator: LvalueRef<CxxAllocator<i8>>,
    other: LvalueRef<CxxAllocator<i8>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_49(
    a: LvalueRef<Const<CxxAllocator<i8>>>,
    b: LvalueRef<Const<CxxAllocator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_50(
    allocator: LvalueRef<CxxAllocator<(Value<i8>, Value<i8>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_51(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_52(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_53(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<CxxAllocator<i8>>,
    other: LvalueRef<Const<CxxAllocator<i8>>>,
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
pub struct std_equal_to_char_ {}
impl std_equal_to_char_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i8>>,
        b: LvalueRef<Const<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { (a.read()) as i32 } == { (b.read()) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_void_ {}
impl std_greater_void_ {
    pub fn operator_call_1_struct_std_pair_int__class_std_basic_string_char____ref_struct_std_pair_int__class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<(Value<i32>, Value<Vec<i8>>)>,
        b: LvalueRef<(Value<i32>, Value<Vec<i8>>)>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return LessThanComparable::is_less(
            ((b).clone()).bind_lvalue_const(),
            ((a).clone()).bind_lvalue_const(),
        );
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
        return { a.read() } > { b.read() };
    }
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
pub struct std___cpp2rust_key_of_map_char__char_ {}
impl std___cpp2rust_key_of_map_char__char_ {
    pub fn key(value: LvalueRef<Const<(Value<i8>, Value<i8>)>>) -> LvalueRef<Const<i8>> {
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_char__char__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i8>, Value<i8>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i8>, Value<i8>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i8>, Value<i8>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_24 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i8>, Value<i8>)>>::null() , } } } }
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_25 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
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
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_26 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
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
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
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
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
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
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_27(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { position : <std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >::default() , } } } }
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
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_char__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i8>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_char__false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i8>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i8> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_char__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_char__false_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_char__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i8>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_char__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i8>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_char__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_char__true_ {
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
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_deque_iterator_int__false_ = (*this.upgrade().deref()).clone();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std___cpp2rust_deque_iterator_int__false_ {
    fn default() -> Self {
        {
            std___cpp2rust_deque_iterator_int__false_ {
                __slots_: Ptr::<Ptr<i32>>::null(),
                __mask_: 0_usize,
                __position_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_sub_55(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return ((field!(a, __position_).read()).wrapping_sub(field!(b, __position_).read())) as isize;
}
pub fn operator_eq_56(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
pub fn operator_ne_57(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_58(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_char__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_char__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_59(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_char__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_char__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_char__std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i8>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i8>,
}
impl std_deque_char__std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<i8>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_char__std_allocator_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i8>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_33(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_deque_char__std_allocator_char__::__append_70_class_std___cpp2rust_deque_iterator_char__true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_char__std_allocator_char__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_char__std_allocator_char__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_char__std_allocator_char__>) {
        let other = other.as_pointer();
        field!(this, slots_).write(field!(other, slots_).cloned());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, first_).write(field!(other, first_).read());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        field!(other, slots_).write(Ptr::<Ptr<i8>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_char__false_ {
        let this = this.as_pointer();
        return {
            std_deque_char__std_allocator_char__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_char__true_ {
        let this = this.const_cast();
        return {
            std_deque_char__std_allocator_char__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_char__false_ {
        let this = this.as_pointer();
        return {
            std_deque_char__std_allocator_char__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_char__true_ {
        let this = this.const_cast();
        return {
            std_deque_char__std_allocator_char__::__const_iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i8> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<i8> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_char__std_allocator_char__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    (field!(this, size_).read()).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i8>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_char__std_allocator_char__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_char__std_allocator_char__::__new_63_const_char_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i8>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_char__std_allocator_char__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_char__std_allocator_char__::__new_63_char(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        {
            std_deque_char__std_allocator_char__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_char__std_allocator_char__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_char__std_allocator_char__::pop_front(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i8>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_23(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_char__std_allocator_char__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_char__std_allocator_char__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_38(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            {
                std_deque_char__std_allocator_char__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_char__false_> =
                    Rc::new(RefCell::new({
                        std_deque_char__std_allocator_char__::begin_19(LvalueRef::bind(
                            (other).clone(),
                        ))
                    }));
                'loop_: while {
                    temporary!(__tmp_8: Value<std___cpp2rust_deque_iterator_char__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_8 = Rc::new(RefCell::new({
                                std_deque_char__std_allocator_char__::end_22(LvalueRef::bind(
                                    (other).clone(),
                                ))
                            }))
                        );
                        operator_ne_59(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_8.as_pointer()),
                        )
                    }
                } {
                    'for_body: {
                        {
                            std_deque_char__std_allocator_char__::push_back_46(
                                LvalueRef::bind(this.clone()),
                                RvalueRef::bind(
                                    ({
                                        std___cpp2rust_deque_iterator_char__false_::operator_deref(
                                            LvalueRef::bind(position.as_pointer()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        };
                    }
                    std___cpp2rust_deque_iterator_char__false_::operator_inc_7(LvalueRef::bind(
                        position.as_pointer(),
                    ));
                }
            }
            ({ std_deque_char__std_allocator_char__::clear(LvalueRef::bind((other).clone())) });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_char__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_char__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_char__false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_char__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_char__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_char__true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i8>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i8>::null())
                .collect::<Box<[Ptr<i8>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i8>) {
        let this = this.as_pointer();
        {
            std_deque_char__std_allocator_char__::__reserve_one(LvalueRef::bind(this.clone()))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_char__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_char__true_,
        last: std___cpp2rust_deque_iterator_char__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_char__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_char__true_> = Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < field!(this, size_).read())
            && ({
                operator_ne_58(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        {
            let __rhs = ({
                std___cpp2rust_deque_iterator_char__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read();
            ({
                std_deque_char__std_allocator_char__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    assigned,
                )
            })
            .as_pointer()
            .write(__rhs);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_char__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        'loop_: while field!(this, size_).read() > assigned {
            {
                std_deque_char__std_allocator_char__::pop_back(LvalueRef::bind(this.clone()))
            };
        }
        ({
            std_deque_char__std_allocator_char__::__append_70_class_std___cpp2rust_deque_iterator_char__true_ ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
        });
    }
    fn __new_63_const_char_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i8>>) -> Ptr<i8> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_19(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_char(this: LvalueRef<Self>, args: RvalueRef<i8>) -> Ptr<i8> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_22(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_char__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_char__true_,
        last: std___cpp2rust_deque_iterator_char__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_char__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_char__true_> = Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_58(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_deque_char__std_allocator_char__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_char__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            };
            std___cpp2rust_deque_iterator_char__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_char__std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_char__std_allocator_char__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_char__std_allocator_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_char__std_allocator_char__>>,
    ) -> LvalueRef<std_deque_char__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_49(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_deque_char__std_allocator_char__::clear(LvalueRef::bind(this.clone()))
                };
            }
            ({
                __cpp2rust_copy_allocator_54(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_deque_char__std_allocator_char__::assign_15_class_std___cpp2rust_deque_iterator_char__true__0 ( LvalueRef::bind(this.clone()) ,   { std_deque_char__std_allocator_char__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_char__std_allocator_char__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_char__std_allocator_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_char__std_allocator_char__>,
    ) -> LvalueRef<std_deque_char__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_deque_char__std_allocator_char__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_43(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_48(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_deque_char__std_allocator_char__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_deque_char__std_allocator_char__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_deque_int__std_allocator_int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        mut first: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
        mut last: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_deque_int__std_allocator_int__::__append_70_class_std_reverse_iterator_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____ ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn push_front_49(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_int__std_allocator_int__::__link_front(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_28(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone()))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __link_front(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone()))
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_dec();
        });
        elem!(
            field!(this, slots_).cloned(),
            field!(this, first_).read() & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_20(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_21(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std_reverse_iterator_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____(
        this: LvalueRef<Self>,
        first : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
        last : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
    ) {
        let this = this.as_pointer();
        let first : Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >  = Rc::new(RefCell::new(first)) ;
        let last : Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >  = Rc::new(RefCell::new(last)) ;
        'loop_: while {
            operator_ne_1(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_deque_int__std_allocator_int__::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer() ) , )
            };
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_char_ {}
impl std_hash_char_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i8) -> usize {
        let this = this.const_cast();
        return value as usize;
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
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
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
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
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
impl std___cpp2rust_hash_node_std_pair_const_char__char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i8>, Value<i8>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_char__char__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<i8>, Value<i8>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_char__char__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i8>, Value<i8>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_pair_const_char__char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(2)]
    pub value: (Value<i8>, Value<i8>),
}
pub fn __cpp2rust_next_bucket_count_60(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_61.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_62.with(|rc| rc.borrow()[__idx0])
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
            primes_62.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i8>, Value<i8>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i8>, Value<i8>);
    type Pointer = Ptr<(Value<i8>, Value<i8>)>;
    type Reference = LvalueRef<(Value<i8>, Value<i8>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i8>, Value<i8>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base),
                )
            }),
            value
        );
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i8>, Value<i8>);
    type Pointer = Ptr<(Value<i8>, Value<i8>)>;
    type Reference = LvalueRef<Const<(Value<i8>, Value<i8>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_ne_63(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_64(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>>,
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
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_char__char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_char__char___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_char__char___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i8>, Value<i8>);
    type Pointer = Ptr<(Value<i8>, Value<i8>)>;
    type Reference = LvalueRef<(Value<i8>, Value<i8>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_char__char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_char__char___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_char__char___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_char__char___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i8>, Value<i8>);
    type Pointer = Ptr<(Value<i8>, Value<i8>)>;
    type Reference = LvalueRef<Const<(Value<i8>, Value<i8>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_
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
    hash_: std_hash_char_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_char_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i8>, Value<i8>)>,
}
impl std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i8>, Value<i8>)> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_char_ >>, equal: LvalueRef<Const<std_equal_to_char_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__insert_all_80_const_struct_std_pair_const_char__char__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_29 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_25 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_char__char___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>, Value<bool>) > , value: LvalueRef<Const<(Value<i8>, Value<i8>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > =   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__find_91_char ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__new_77_const_struct_std_pair_const_char__char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn find_61 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i8 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_char__char___true_::constructor_2(__v.as_pointer(), (  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__find_91_char ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  key.read()  , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_9: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_9 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_64 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_9.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__new_77_struct_std_pair_const_char__char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i8 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_60 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > =   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__find_91_char ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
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
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > =   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__new_77_struct_std_pair_const_char__char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_struct_std_pair_const_char__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i8>, Value<i8>) >>, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_char__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i8>, Value<i8>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_char__char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i8>, Value<i8>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_struct_std_pair_const_char__char__ptr ( this: LvalueRef<Self> , mut first : Ptr< (Value<i8>, Value<i8>) > , mut last : Ptr< (Value<i8>, Value<i8>) > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __find_91_char ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i8 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_char__char__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_char__char__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_char_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_char__char__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_50 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_61: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_62: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ , }
impl std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<i8>, Value<i8>)> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_char_ >>, __a3: LvalueRef<Const<std_equal_to_char_ >>, __a4: LvalueRef<Const<CxxAllocator<(Value<i8>, Value<i8>)> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ostream_iterator_int__char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    delimiter_: Ptr<i8>,
}
impl std_ostream_iterator_int__char__std_char_traits_char__ {
    pub fn constructor_2(this: Ptr<Self>, stream: LvalueRef<Stream>, mut delimiter: Ptr<i8>) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, delimiter_).write((delimiter).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_10 = { value.read() };
            field!(this, stream_)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.put(__tmp_10));
        };
        if !((field!(this, delimiter_).cloned()).is_null()) {
            {
                let mut __tmp_11 = { field!(this, delimiter_).cloned() };
                field!(this, stream_)
                    .cloned()
                    .with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_11)));
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ostream_iterator_int__char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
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
        key: LvalueRef<Const<Vec<i8>>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write((*key.upgrade().deref()).clone());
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args_0: RvalueRef<u64>,
        args_1: LvalueRef<Const<Vec<i8>>>,
    ) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((
            Rc::new(RefCell::new((args_0.read()) as i32)),
            Rc::new(RefCell::new({ (*args_1.upgrade().deref()).clone() })),
        ));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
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
pub fn __cpp2rust_tree_next_66(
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
pub fn __cpp2rust_tree_previous_67(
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
pub fn __cpp2rust_tree_replace_68(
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
pub fn __cpp2rust_tree_rotate_left_69(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_68((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_70(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_68((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_71(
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
                    __cpp2rust_tree_rotate_left_69((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_70((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_70((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_69((header).clone(), (grandparent).clone())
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
        let __rhs = { __cpp2rust_tree_next_66(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_66(field!(this, __link_).cloned()) };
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
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value)   ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_66(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_66(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_previous_67(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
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
        field!(this, __link_).write(field!(other, __link_).cloned());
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
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_66(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_66(field!(this, __link_).cloned()) };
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
pub fn operator_eq_72(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_73(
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
pub fn operator_ne_74(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_75(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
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
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_30 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_12 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_73 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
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
} previous =   { __cpp2rust_tree_previous_67 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_71 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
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
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_14: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_14,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_14.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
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
} fn __new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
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
  { __cpp2rust_copy_allocator_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_greater_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_31 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_15 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_74 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_15.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
link = if   { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} return parent ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_71 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); { return   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   , (node ).clone() , ) }   ;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); { let key : Ptr< i32 > = (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ;
;
;
let mut next : Ptr< std___cpp2rust_tree_link > = (hint . __link_ ).clone() ;
;
;
if (  { (next ).clone() } != { field!(this , header_).cloned()  }  ) && (   { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (next ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { next =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} else if (  { (next ).clone() } != { field!(field!(this , header_).cloned() , left).cloned()  }  ) && (   { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key (   { __cpp2rust_tree_previous_67 ( (next ).clone() , ) }   , ) }   ).const_cast() ) , ) }   ) { next =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__upper_bound_82_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} let mut left : bool = if  { (next ).clone() } == { field!(this , header_).cloned()  }  {   field!(this , size_).read() == 0_usize   } else { ( field!(next , left).cloned() ).is_null() } ;
;
;
  { __cpp2rust_tree_insert_71 ( field!(this , header_).cloned() , if left { (next ).clone() } else {   { __cpp2rust_tree_previous_67 ( (next ).clone() , ) }   } , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn emplace_45_unsigned_long_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args_0: RvalueRef<u64 >, args_1: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_node ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_77_unsigned_long_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) }   , ) }   ;
} fn __new_77_unsigned_long_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<u64 >, args_1: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __upper_bound_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if   { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_41 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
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
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_43_const_int_ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_32 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , value: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_17: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_17,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_17.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_18 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_75 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_18.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_67 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_71 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_19: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_19,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_19.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_40 ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} first . prefix_inc () ;
} } fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_42 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_47 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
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
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_21: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_20: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(( *( *temporary!(__tmp_21,   { std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::try_emplace_10 ( LvalueRef::bind(this.clone()) , __tmp_21.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_10 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast();   { std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::__try_emplace_18_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_22: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_22 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_22.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_multimap_int__std_basic_string_char___std_greater_int___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_greater_int_,
}
impl std_multimap_int__std_basic_string_char___std_greater_int___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ , }
impl std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Item_ {}
impl std_default_delete_Item_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Item>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(56usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Discounted_ {}
impl std_default_delete_Discounted_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Discounted>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(64usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Bundle_ {}
impl std_default_delete_Bundle_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Bundle>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(80usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Item>,
        _a1: LvalueRef<std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        mut p: Ptr<Item>,
        _a1: LvalueRef<std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        mut p: Ptr<Item>,
        _a1: LvalueRef<std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_>,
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
pub struct std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Item>,
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Item>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Item>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Item_> =
            Rc::new(RefCell::new(<std_default_delete_Item_>::default()));
        std_default_delete_Item_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Discounted>,
}
impl std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Discounted>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Discounted>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Discounted_> =
            Rc::new(RefCell::new(<std_default_delete_Discounted_>::default()));
        std_default_delete_Discounted_::operator_call(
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
pub struct std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Bundle>,
}
impl std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Bundle>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Bundle>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Bundle_> =
            Rc::new(RefCell::new(<std_default_delete_Bundle_>::default()));
        std_default_delete_Bundle_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Item>) {
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Discounted__std_default_delete_Discounted__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Discounted__std_default_delete_Discounted__::release(
                    LvalueRef::bind((other).clone()),
                )
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub fn constructor_7_3(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Bundle__std_default_delete_Bundle__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_4_3(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Bundle__std_default_delete_Bundle__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Item__std_default_delete_Item__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_,
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_4_2(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Item__std_default_delete_Item__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Item> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Item> {
        let this = this.as_pointer();
        let mut p: Ptr<Item> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Item>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Item__std_default_delete_Item__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Item>::null());
    }
}
impl std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Discounted>) {
        std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_,
}
impl std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Discounted> {
        let this = this.as_pointer();
        let mut p: Ptr<Discounted> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Discounted>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Discounted>::null());
    }
}
impl std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Bundle>) {
        std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_,
}
impl std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Bundle> {
        let this = this.as_pointer();
        let mut p: Ptr<Bundle> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Bundle>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Bundle>::null());
    }
}
pub fn make_unique_76(
    __return: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    args: LvalueRef<Const<Item>>,
) {
    let args = args.const_cast();
    std_unique_ptr_Item__std_default_delete_Item__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Item as ZeroInitialization>::zero_init());
        Item::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    });
    return;
}
pub fn make_unique_77(
    __return: Ptr<std_unique_ptr_Discounted__std_default_delete_Discounted__>,
    args: LvalueRef<Const<Discounted>>,
) {
    let args = args.const_cast();
    std_unique_ptr_Discounted__std_default_delete_Discounted__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<Discounted as ZeroInitialization>::zero_init());
            Discounted::constructor_3(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        },
    );
    return;
}
pub fn make_unique_78(
    __return: Ptr<std_unique_ptr_Bundle__std_default_delete_Bundle__>,
    args: LvalueRef<Const<Bundle>>,
) {
    let args = args.const_cast();
    std_unique_ptr_Bundle__std_default_delete_Bundle__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Bundle as ZeroInitialization>::zero_init());
        Bundle::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    });
    return;
}
impl std_shared_ptr_Item_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Item>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_Item_::__new_block_39_class_Item((p).clone(), FalseType) });
        {
            std_shared_ptr_Item_::__share_this_43_class_Item(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl std_shared_ptr_Item_ {
    pub fn constructor_12_2(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Discounted_>) {
        let other = other.as_pointer();
        field!(this, pointer_)
            .write((field!(other, pointer_).cloned()).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<Discounted>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
impl std_shared_ptr_Item_ {
    pub fn constructor_12_3(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Bundle_>) {
        let other = other.as_pointer();
        field!(this, pointer_)
            .write((field!(other, pointer_).cloned()).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<Bundle>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Item_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Item>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Item_ {
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Item_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<Item>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Item_>) {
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
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Item> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Item> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    fn __new_block_39_class_Item(mut p: Ptr<Item>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(56usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_Item_ as ZeroInitialization>::zero_init());
                    std___pointer_block_Item_::constructor_1(__p.clone(), (p).clone());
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
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_Item_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Item>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_Item(this: LvalueRef<Self>, mut p: Ptr<Item>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Item_::__share_42_class_Item_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_Item_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl MoveAssignable for std_shared_ptr_Item_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Item_>,
    ) -> LvalueRef<std_shared_ptr_Item_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_23: Value<std_shared_ptr_Item_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_Item_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_23,
                        std_shared_ptr_Item_::constructor_11(
                            __tmp_23.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_shared_ptr_Discounted_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Discounted>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write({
            std_shared_ptr_Discounted_::__new_block_39_class_Discounted((p).clone(), FalseType)
        });
        {
            std_shared_ptr_Discounted_::__share_this_43_class_Discounted(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Discounted_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Discounted>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Discounted_ {
    fn __new_block_39_class_Discounted(
        mut p: Ptr<Discounted>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(64usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_Discounted_ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_Discounted_::constructor_1(__p.clone(), (p).clone());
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
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_Discounted_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Discounted>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_Discounted(this: LvalueRef<Self>, mut p: Ptr<Discounted>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Discounted_::__share_42_class_Discounted_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_Discounted_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_Bundle_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Bundle>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_Bundle_::__new_block_39_class_Bundle((p).clone(), FalseType) });
        {
            std_shared_ptr_Bundle_::__share_this_43_class_Bundle(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Bundle_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Bundle>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Bundle_ {
    fn __new_block_39_class_Bundle(mut p: Ptr<Bundle>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(80usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_Bundle_ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_Bundle_::constructor_1(__p.clone(), (p).clone());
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
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_Bundle_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Bundle>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_Bundle(this: LvalueRef<Self>, mut p: Ptr<Bundle>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Bundle_::__share_42_class_Bundle_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_Bundle_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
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
            {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn acquire_used(mut block: Ptr<std___control_block>) -> bool {
        if (block).is_null() {
            return false;
        }
        let uses: Value<i64> = Rc::new(RefCell::new(::libcc2rs::atomic_load(field_ptr!(
            block, uses
        ))));
        'loop_: while (*uses.borrow()) != 0_i64 {
            if ::libcc2rs::atomic_compare_exchange(
                field_ptr!(block, uses),
                uses.as_pointer(),
                { (*uses.borrow()) + 1_i64 },
                |__a, __b| __a == __b,
            ) {
                return true;
            }
        }
        return false;
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    std___control_block::dispose_virtual(LvalueRef::bind((block).clone()))
                };
                {
                    std___control_block::release_weak((block).clone())
                };
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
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
        field!(this, uses).write(field!(_a0, uses).read());
        field!(this, weak_uses).write(field!(_a0, weak_uses).read());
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
pub struct std___pointer_block_Item_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Item>,
}
impl std___pointer_block_Item_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Item_>(c"St15__pointer_blockI4ItemE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Item_>(offset_of_field!(
                std___pointer_block_Item_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Item_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Item_>(offset_of_field!(
                std___pointer_block_Item_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Item_>(offset_of_field!(
                std___pointer_block_Item_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Item_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Item_>(offset_of_field!(
                    std___pointer_block_Item_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Item_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Item_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Item_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Item_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Item_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Item_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Item>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Item_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Item_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Item_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Item_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Item_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_Discounted_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Discounted>,
}
impl std___pointer_block_Discounted_ {
    const __VTABLE_0: std___control_block_VTable =
        std___control_block_VTable {
            __type: TypeInfo::of::<std___pointer_block_Discounted_>(
                c"St15__pointer_blockI10DiscountedE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___pointer_block_Discounted_>(
                    offset_of_field!(std___pointer_block_Discounted_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___pointer_block_Discounted_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___pointer_block_Discounted_>(
                    offset_of_field!(std___pointer_block_Discounted_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___pointer_block_Discounted_>(
                    offset_of_field!(std___pointer_block_Discounted_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            dispose: |__this| {
                std___pointer_block_Discounted_::dispose(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___pointer_block_Discounted_>(
                        offset_of_field!(std___pointer_block_Discounted_, __base),
                    ),
                ))
            },
            deleter: |__this, __a0| {
                std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
            },
        };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Discounted_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Discounted_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Discounted_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Discounted_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Discounted_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Discounted_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Discounted>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Discounted_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Discounted_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Discounted_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Discounted_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Discounted_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_Bundle_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Bundle>,
}
impl std___pointer_block_Bundle_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Bundle_>(c"St15__pointer_blockI6BundleE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Bundle_>(offset_of_field!(
                std___pointer_block_Bundle_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Bundle_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Bundle_>(offset_of_field!(
                std___pointer_block_Bundle_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Bundle_>(offset_of_field!(
                std___pointer_block_Bundle_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Bundle_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Bundle_>(offset_of_field!(
                    std___pointer_block_Bundle_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Bundle_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Bundle_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Bundle_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Bundle_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Bundle_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Bundle_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Bundle>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Bundle_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Bundle_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Bundle_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Bundle_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Bundle_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_Item_ {}
impl std_shared_ptr_Item_ {}
impl std_shared_ptr_Item_ {}
impl std_shared_ptr_Discounted_ {}
impl std_shared_ptr_Bundle_ {}
pub fn make_shared_79(
    __return: Ptr<std_shared_ptr_Item_>,
    args_0: Ptr<i8>,
    args_1: RvalueRef<Money>,
) {
    let args_1 = args_1.as_pointer();
    let mut p: Ptr<Item> = {
        temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<Item as ZeroInitialization>::zero_init());
            Item::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new({
                        let mut __bytes = (args_0).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                { *args_1.upgrade().deref() },
            );
            __p
        }
    };
    std_shared_ptr_Item_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_80(
    __return: Ptr<std_shared_ptr_Discounted_>,
    args_0: Ptr<i8>,
    args_1: RvalueRef<Money>,
    args_2: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<Discounted> = {
        temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<Discounted as ZeroInitialization>::zero_init());
            Discounted::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new({
                        let mut __bytes = (args_0).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                { *args_1.upgrade().deref() },
                args_2.read(),
            );
            __p
        }
    };
    std_shared_ptr_Discounted_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_81(__return: Ptr<std_shared_ptr_Bundle_>, args: LvalueRef<Bundle>) {
    let args = args.as_pointer();
    let mut p: Ptr<Bundle> = {
        let __p = Ptr::alloc(<Bundle as ZeroInitialization>::zero_init());
        Bundle::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
    std_shared_ptr_Bundle_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__
{
    #[offset(0)]
    #[byte_size(24)]
    c: CxxVector<(Value<i32>, Value<Vec<i8>>)>,
    #[offset(24)]
    #[byte_size(1)]
    comp: std_greater_void_,
}
impl std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__ { pub  fn constructor_1(this: Ptr<Self>, ) { CxxVector::construct( field_ptr!(this, c) , ()) ;
field!(this, comp).write(<std_greater_void_ >::default() ); } pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ((*this .upgrade().deref()) . c ).empty() ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return ((*this .upgrade().deref()) . c ).size() ;
} pub fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >> { let this = this.const_cast(); return LvalueRef ::bind (  { ((*this .upgrade().deref()) . c ).front() }  ) ;
} pub fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); CxxVector::push_back((field_ptr!(this , c) ).bind_lvalue(), ((value ).clone()).bind_rvalue()) ;
{ temporary!(__tmp_26: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_27: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_26 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_27 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); push_heap_82 ( ParameterObject::bind(__tmp_26.as_pointer()) , ParameterObject::bind(__tmp_27.as_pointer()) , field!(this , comp).read() , ) }   } ;
} pub fn pop ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { temporary!(__tmp_28: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_29: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_28 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_29 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); pop_heap_83 ( ParameterObject::bind(__tmp_28.as_pointer()) , ParameterObject::bind(__tmp_29.as_pointer()) , field!(this , comp).read() , ) }   } ;
CxxVector::pop_back((field_ptr!(this , c) ).bind_lvalue()) ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct( field_ptr!(this, c) , ((field_ptr!(_a0 , c) ).bind_rvalue(),)) ;
field!(this, comp).write({ (*_a0.upgrade().deref()) . comp  } ); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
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
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_stack_char__std_deque_char__std_allocator_char___ {
    #[offset(0)]
    #[byte_size(40)]
    c: std_deque_char__std_allocator_char__,
}
impl std_stack_char__std_deque_char__std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_char__std_allocator_char__::constructor_1(field_ptr!(this, c));
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            std_deque_char__std_allocator_char__::empty(LvalueRef::bind(field_ptr!(this, c)))
        };
    }
    pub fn top_11(this: LvalueRef<Self>) -> LvalueRef<i8> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_char__std_allocator_char__::back_43(LvalueRef::bind(field_ptr!(this, c)))
            })
            .as_pointer(),
        );
    }
    pub fn push_13(this: LvalueRef<Self>, value: LvalueRef<Const<i8>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_char__std_allocator_char__::push_back_45(
                LvalueRef::bind(field_ptr!(this, c)),
                LvalueRef::bind((value).clone()),
            )
        };
    }
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_char__std_allocator_char__::pop_back(LvalueRef::bind(field_ptr!(this, c)))
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_stack_char__std_deque_char__std_allocator_char___>>,
    ) {
        let _a0 = _a0.const_cast();
        std_deque_char__std_allocator_char__::constructor_7(
            field_ptr!(this, c),
            LvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        _a0: RvalueRef<std_stack_char__std_deque_char__std_allocator_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_deque_char__std_allocator_char__::constructor_9(
            field_ptr!(this, c),
            RvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
}
pub fn operator_add_84(a: Money, mut b: Money) -> Money {
    let a: Value<Money> = Rc::new(RefCell::new(a));
    return *({ Money::operator_add_assign(LvalueRef::bind(a.as_pointer()), b) })
        .as_pointer()
        .upgrade()
        .deref();
}
pub fn operator_mul_85(mut a: Money, mut n: i32) -> Money {
    return {
        let __v: Value<Money> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Money::constructor_2(__v.as_pointer(), a.cents_ * (n as i64));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_lt_86(mut a: Money, mut b: Money) -> bool {
    return a.cents_ < b.cents_;
}
pub fn operator_eq_87(mut a: Money, mut b: Money) -> bool {
    return a.cents_ == b.cents_;
}
pub fn operator_shl_88(os: LvalueRef<Stream>, mut m: Money) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let mut f: i8 = os.with_mut(|__v: &mut Stream| __v.set_fill(('0' as i8) as u8)) as i8;
    {
        match (
            {
                {
                    {
                        os.with_mut(|__v: &mut Stream| __v.put('$' as i8));
                    };
                    {
                        let mut __tmp_31 = { m.cents_ / 100_i64 };
                        os.with_mut(|__v: &mut Stream| __v.put(__tmp_31));
                    }
                };
                {
                    os.with_mut(|__v: &mut Stream| __v.put('.' as i8));
                    (os).clone()
                }
            },
            { SetWidth(2) },
        ) {
            (__tmp_30, mut __tmp_32) => {
                __tmp_30.with_mut(|__v: &mut Stream| __v.put(__tmp_32));
            }
        };
        {
            let mut __tmp_33 = { m.cents_ % 100_i64 };
            os.with_mut(|__v: &mut Stream| __v.put(__tmp_33));
        }
    };
    os.with_mut(|__v: &mut Stream| __v.set_fill((f) as u8)) as i8;
    return LvalueRef::bind((os).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Money {
    #[offset(0)]
    cents_: i64,
}
impl Money {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut c: i64) {
        field!(this, cents_).write(c);
    }
    pub fn parse(s: LvalueRef<Const<Vec<i8>>>) -> Money {
        let s = s.const_cast();
        let mut dot: usize = (*s.upgrade().deref()).find_chars(&['.' as i8], 0_usize);
        let mut whole: i64 = {
            temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_34 = Rc::new(RefCell::new({
                        let mut __tmp1 = (*s.upgrade().deref())[(0_usize)
                            ..::std::cmp::min(
                                (0_usize).saturating_add(dot),
                                (*s.upgrade().deref()).len().saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                );
                stol_89(
                    LvalueRef::bind(__tmp_34.as_pointer()),
                    Ptr::<usize>::null(),
                    10,
                )
            }
        };
        let mut frac: i64 = {
            temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if dot == usize::MAX {
                0_i64
            } else {
                {
                    temporary!(
                        __tmp_35 = Rc::new(RefCell::new(
                            match (temporary!(
                                __tmp_37 = Rc::new(RefCell::new({
                                    let mut __tmp2 = {
                                        let mut __tmp_38 = { (dot).wrapping_add(1_usize) };
                                        let mut __tmp1 = (*s.upgrade().deref())[(__tmp_38)
                                            ..::std::cmp::min(
                                                (__tmp_38).saturating_add(usize::MAX),
                                                (*s.upgrade().deref()).len().saturating_sub(1),
                                            )]
                                            .to_vec();
                                        __tmp1.push(0);
                                        __tmp1
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b"00"))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                }))
                            ),)
                            {
                                (__tmp_36,) => {
                                    {
                                        let mut __tmp1 = (*__tmp_36.upgrade().deref())[(0_usize)
                                            ..::std::cmp::min(
                                                (0_usize).saturating_add(2_usize),
                                                (*__tmp_36.upgrade().deref())
                                                    .len()
                                                    .saturating_sub(1),
                                            )]
                                            .to_vec();
                                        __tmp1.push(0);
                                        __tmp1
                                    }
                                }
                            }
                        ))
                    );
                    stol_89(
                        LvalueRef::bind(__tmp_35.as_pointer()),
                        Ptr::<usize>::null(),
                        10,
                    )
                }
            }
        };
        return {
            let __v: Value<Money> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Money::constructor_2(__v.as_pointer(), (whole * 100_i64) + frac);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut o: Money) -> LvalueRef<Money> {
        let this = this.as_pointer();
        {
            field!(this, cents_).with_mut(|__v| *__v = *__v + o.cents_)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn to_f64(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (field!(this, cents_).read() as f64) / 100_f64;
    }
}
impl Default for Money {
    fn default() -> Self {
        { Money { cents_: 0_i64 } }
    }
}
pub fn operator_literal__usd_90(mut d: u64) -> Money {
    return {
        let __v: Value<Money> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Money::constructor_2(__v.as_pointer(), (d as i64) * 100_i64);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_shl_92(os: LvalueRef<Stream>, i: LvalueRef<Const<Item>>) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let i = i.const_cast();
    {
        Item::describe_virtual(LvalueRef::bind((i).clone()), LvalueRef::bind((os).clone()))
    };
    return LvalueRef::bind(
        ({
            operator_shl_88(
                LvalueRef::bind({
                    os.with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" @ ")))
                    });
                    (os).clone()
                }),
                { Item::price_virtual(LvalueRef::bind((i).clone())) },
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(56)]
pub struct Item {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Item_VTable>,
    #[offset(8)]
    id_: i32,
    #[offset(16)]
    #[byte_size(32)]
    name_: Vec<i8>,
    #[offset(48)]
    #[byte_size(8)]
    price_: Money,
}
pub struct Item_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Item>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Item>),
    pub __destroy: fn(Ptr<Item>),
    pub price: fn(LvalueRef<Const<Item>>) -> Money,
    pub clone: fn(LvalueRef<Const<Item>>, Ptr<std_unique_ptr_Item__std_default_delete_Item__>),
    pub describe: fn(LvalueRef<Const<Item>>, LvalueRef<Stream>),
}
impl Item {
    const __VTABLE_0: Item_VTable = Item_VTable {
        __type: TypeInfo::of::<Item>(c"4Item"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        price: |__this| Item::price(LvalueRef::bind(__this.const_cast())),
        clone: |__this, __a0| Item::clone(LvalueRef::bind(__this.const_cast()), __a0),
        describe: |__this, __a0| Item::describe(LvalueRef::bind(__this.const_cast()), __a0),
    };
    pub fn price_virtual(this: LvalueRef<Const<Item>>) -> Money {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().price;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<Item>>,
        __a0: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this, __a0)
    }
    pub fn describe_virtual(this: LvalueRef<Const<Item>>, __a0: LvalueRef<Stream>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().describe;
        __f(this, __a0)
    }
}
impl Item {
    fn delete_virtual(__p: Ptr<Item>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Item {
    fn destroy_virtual(this: LvalueRef<Item>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>, mut p: Money) {
        let n = n.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Item::__VTABLE_0));
        field!(this, id_).write(*(*next__91.with(Value::clone).borrow_mut()).prefix_inc());
        field!(this, name_).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, price_).write(p);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Item>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Item::__VTABLE_0));
        field!(this, id_).write(field!(_a0, id_).read());
        field!(this, name_).write(((*_a0.upgrade().deref()).name_).clone());
        field!(this, price_).write(field!(_a0, price_).read());
    }
    pub fn price(this: LvalueRef<Const<Self>>) -> Money {
        let this = this.const_cast();
        return field!(this, price_).read();
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        let this = this.const_cast();
        {
            make_unique_76(__return.clone(), LvalueRef::bind((this).clone()))
        };
        return;
    }
    pub fn describe(this: LvalueRef<Const<Self>>, os: LvalueRef<Stream>) {
        let this = this.const_cast();
        let os = os.as_pointer();
        {
            {
                {
                    {
                        os.with_mut(|__v: &mut Stream| __v.put('#' as i8));
                    };
                    {
                        let mut __tmp_39 = { field!(this, id_).read() };
                        os.with_mut(|__v: &mut Stream| __v.put(__tmp_39));
                    }
                };
                {
                    os.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_40 = { field!(this, name_).cloned() };
                os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_40)));
            }
        };
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, name_).as_pointer());
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, id_).read();
    }
}
impl Destructible for Item {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Item::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    static next__91: Value<i32> = Rc::new(RefCell::new(100));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Discounted {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: Item,
    #[offset(56)]
    pct_: i32,
}
impl Discounted {
    const __VTABLE_0: Item_VTable = Item_VTable {
        __type: TypeInfo::of::<Discounted>(c"10Discounted"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Discounted>(offset_of_field!(Discounted, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Discounted>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Discounted>(offset_of_field!(Discounted, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Discounted>(offset_of_field!(Discounted, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        price: |__this| {
            Discounted::price(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<Discounted>(offset_of_field!(Discounted, __base)),
            ))
        },
        clone: |__this, __a0| {
            Discounted::clone(
                LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<Discounted>(offset_of_field!(Discounted, __base)),
                ),
                __a0,
            )
        },
        describe: |__this, __a0| {
            Discounted::describe(
                LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<Discounted>(offset_of_field!(Discounted, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn price_virtual(this: LvalueRef<Const<Discounted>>) -> Money {
        Item::price_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<Discounted>>,
        __a0: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        Item::clone_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn describe_virtual(this: LvalueRef<Const<Discounted>>, __a0: LvalueRef<Stream>) {
        Item::describe_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Discounted {
    fn delete_virtual(__p: Ptr<Discounted>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Discounted {
    fn destroy_virtual(this: LvalueRef<Discounted>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Discounted {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>, mut p: Money, mut pct: i32) {
        let n = n.as_pointer();
        {
            temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Item::constructor_1(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_41 = Rc::new(RefCell::new(
                        n.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                    ))
                )),
                p,
            )
        };
        field!(field!(this, __base), __vptr).write(VPtr::new(&Discounted::__VTABLE_0));
        field!(this, pct_).write(pct);
    }
    pub fn price(this: LvalueRef<Const<Self>>) -> Money {
        let this = this.const_cast();
        return {
            let __v: Value<Money> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Money::constructor_2(
                __v.as_pointer(),
                ((({
                    Money::to_f64(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        price_
                    )))
                }) * ((100 - field!(this, pct_).read()) as f64))
                    + 0.5_f64) as i64,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_42: Value<std_unique_ptr_Discounted__std_default_delete_Discounted__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_Item__std_default_delete_Item__::constructor_7_2(
                __return.clone(),
                RvalueRef::bind(temporary!(__tmp_42, {
                    make_unique_77(__tmp_42.as_pointer(), LvalueRef::bind((this).clone()))
                })),
            )
        };
        return;
    }
    pub fn describe(this: LvalueRef<Const<Self>>, os: LvalueRef<Stream>) {
        let this = this.const_cast();
        let os = os.as_pointer();
        {
            Item::describe(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind((os).clone()),
            )
        };
        {
            {
                {
                    os.with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" (-")))
                    });
                };
                {
                    let mut __tmp_43 = { field!(this, pct_).read() };
                    os.with_mut(|__v: &mut Stream| __v.put(__tmp_43));
                }
            };
            {
                os.with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"%)")))
                });
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Discounted>>) {
        let _a0 = _a0.const_cast();
        Item::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Discounted::__VTABLE_0));
        field!(this, pct_).write(field!(_a0, pct_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Discounted>) {
        let _a0 = _a0.as_pointer();
        Item::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Discounted::__VTABLE_0));
        field!(this, pct_).write({ (*_a0.upgrade().deref()).pct_ });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(80)]
pub struct Bundle {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: Item,
    #[offset(56)]
    #[byte_size(24)]
    parts_: CxxVector<std_unique_ptr_Item__std_default_delete_Item__>,
}
impl Bundle {
    const __VTABLE_0: Item_VTable = Item_VTable {
        __type: TypeInfo::of::<Bundle>(c"6Bundle"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Bundle>(offset_of_field!(Bundle, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Bundle>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Bundle>(offset_of_field!(Bundle, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Bundle>(offset_of_field!(Bundle, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        price: |__this| {
            Bundle::price(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Bundle>(offset_of_field!(Bundle, __base)),
            ))
        },
        clone: |__this, __a0| {
            Bundle::clone(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Bundle>(offset_of_field!(Bundle, __base)),
                ),
                __a0,
            )
        },
        describe: |__this, __a0| {
            Bundle::describe(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Bundle>(offset_of_field!(Bundle, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn price_virtual(this: LvalueRef<Const<Bundle>>) -> Money {
        Item::price_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<Bundle>>,
        __a0: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        Item::clone_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn describe_virtual(this: LvalueRef<Const<Bundle>>, __a0: LvalueRef<Stream>) {
        Item::describe_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Bundle {
    fn delete_virtual(__p: Ptr<Bundle>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Bundle {
    fn destroy_virtual(this: LvalueRef<Bundle>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Bundle {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        {
            temporary!(__tmp_44: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Item::constructor_1(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_44 = Rc::new(RefCell::new(
                        n.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                    ))
                )),
                <Money>::default(),
            )
        };
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bundle::__VTABLE_0));
        CxxVector::construct(field_ptr!(this, parts_), ());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Bundle>>) {
        let o = o.const_cast();
        Item::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(o, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bundle::__VTABLE_0));
        CxxVector::construct(field_ptr!(this, parts_), ());
        {
            let __begin1: Value<
                RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>,
            > = Rc::new(RefCell::new(((*o.upgrade().deref()).parts_).begin()));
            let __end1: Value<
                RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>,
            > = Rc::new(RefCell::new(((*o.upgrade().deref()).parts_).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let p: Ptr<std_unique_ptr_Item__std_default_delete_Item__> =
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .const_cast();
                {
                    temporary!(__tmp_45: Value<std_unique_ptr_Item__std_default_delete_Item__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back(
                        (field_ptr!(this, parts_)).bind_lvalue(),
                        (temporary!(__tmp_45, {
                            Item::clone_virtual(
                                LvalueRef::bind({
                                    std_unique_ptr_Item__std_default_delete_Item__::operator_arrow(
                                        LvalueRef::bind((p).clone()),
                                    )
                                }),
                                __tmp_45.as_pointer(),
                            )
                        }))
                        .bind_rvalue(),
                    )
                };
            }
        }
    }
    pub fn add(this: LvalueRef<Self>, i: LvalueRef<Const<Item>>) -> LvalueRef<Bundle> {
        let this = this.as_pointer();
        let i = i.const_cast();
        {
            temporary!(__tmp_46: Value<std_unique_ptr_Item__std_default_delete_Item__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(this, parts_)).bind_lvalue(),
                (temporary!(__tmp_46, {
                    Item::clone_virtual(LvalueRef::bind((i).clone()), __tmp_46.as_pointer())
                }))
                .bind_rvalue(),
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn price(this: LvalueRef<Const<Self>>) -> Money {
        let this = this.const_cast();
        {
            temporary!(__tmp_47: Value<RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_48: Value<RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                temporary!(
                    __tmp_47 = Rc::new(RefCell::new(((*this.upgrade().deref()).parts_).begin()))
                );
                temporary!(
                    __tmp_48 = Rc::new(RefCell::new(((*this.upgrade().deref()).parts_).end()))
                );
                accumulate_93(
                    ParameterObject::bind(__tmp_47.as_pointer()),
                    ParameterObject::bind(__tmp_48.as_pointer()),
                    <Money>::default(),
                    lambda!(Generic, {}, |mut m: Money,
                                          p: LvalueRef<
                        Const<std_unique_ptr_Item__std_default_delete_Item__>,
                    >|
                     -> Money {
                        let p = p.const_cast();
                        return {
                            operator_add_84(m, {
                                Item::price_virtual(LvalueRef::bind({
                                    std_unique_ptr_Item__std_default_delete_Item__::operator_arrow(
                                        LvalueRef::bind((p).clone()),
                                    )
                                }))
                            })
                        };
                    }),
                )
            };
        };
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_49: Value<std_unique_ptr_Bundle__std_default_delete_Bundle__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_Item__std_default_delete_Item__::constructor_7_3(
                __return.clone(),
                RvalueRef::bind(temporary!(__tmp_49, {
                    make_unique_78(__tmp_49.as_pointer(), LvalueRef::bind((this).clone()))
                })),
            )
        };
        return;
    }
    pub fn describe(this: LvalueRef<Const<Self>>, os: LvalueRef<Stream>) {
        let this = this.const_cast();
        let os = os.as_pointer();
        {
            Item::describe(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind((os).clone()),
            )
        };
        {
            os.with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" [")))
            });
        };
        let first: Value<bool> = Rc::new(RefCell::new(true));
        {
            let __begin1: Value<
                RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>,
            > = Rc::new(RefCell::new(((*this.upgrade().deref()).parts_).begin()));
            let __end1: Value<
                RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>,
            > = Rc::new(RefCell::new(((*this.upgrade().deref()).parts_).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let p: Ptr<std_unique_ptr_Item__std_default_delete_Item__> =
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .const_cast();
                if {
                    temporary!(__tmp_50: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        temporary!(__tmp_50 = Rc::new(RefCell::new(false)));
                        exchange_94(
                            LvalueRef::bind(first.as_pointer()),
                            RvalueRef::bind(__tmp_50.as_pointer()),
                        )
                    })
                } {
                    {
                        os.with_mut(|__v: &mut Stream| {
                            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b", ")))
                        });
                    };
                }
                {
                    os.with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            &(*({
                                Item::name(LvalueRef::bind({
                                    std_unique_ptr_Item__std_default_delete_Item__::operator_arrow(
                                        LvalueRef::bind((p).clone()),
                                    )
                                }))
                            })
                            .const_cast()
                            .upgrade()
                            .deref()),
                        ))
                    });
                };
            }
        }
        {
            os.with_mut(|__v: &mut Stream| __v.put(']' as i8));
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct TopN_std_pair_int__std_basic_string_char____std_greater_void__ { #[offset(0)] #[byte_size(32)] q_ : std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__ , #[offset(32)] n_ : usize , }
impl TopN_std_pair_int__std_basic_string_char____std_greater_void__ {
    pub fn constructor_1(this: Ptr<Self>, mut n: usize) {
        std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::constructor_1(field_ptr!(this, q_)) ;
        field!(this, n_).write(n);
    }
    pub fn push(this: LvalueRef<Self>, t: ParameterObject<(Value<i32>, Value<Vec<i8>>)>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        {
            std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::push_18 ( LvalueRef::bind(field_ptr!(this , q_) ) , RvalueRef ::bind ( (t ).clone() ) , )
        };
        if ({
            std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::size ( LvalueRef::bind(field_ptr!(this , q_) ) , )
        }) > field!(this, n_).read()
        {
            {
                std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::pop ( LvalueRef::bind(field_ptr!(this , q_) ) , )
            };
        }
    }
    pub fn drain(this: LvalueRef<Self>, __return: Ptr<CxxVector<(Value<i32>, Value<Vec<i8>>)>>) {
        let this = this.as_pointer();
        object!(v, CxxVector<(Value<i32>, Value<Vec<i8>>)>, |v| {
            CxxVector::construct(v.clone(), ())
        });
        'loop_: while !({
            std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::empty ( LvalueRef::bind(field_ptr!(this , q_) ) , )
        }) {
            CxxVector::push_back((v .as_pointer() ).bind_lvalue(), ((  { std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::top ( LvalueRef::bind(field_ptr!(this , q_) ) , ) }   ).const_cast() ).bind_lvalue_const()) ;
            {
                std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::pop ( LvalueRef::bind(field_ptr!(this , q_) ) , )
            };
        }
        {
            temporary!(__tmp_51: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_52: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_51 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_52 = Rc::new(RefCell::new((*v.borrow()).end())));
                reverse_95(
                    ParameterObject::bind(__tmp_51.as_pointer()),
                    ParameterObject::bind(__tmp_52.as_pointer()),
                )
            }
        };
        CxxVector::construct(__return.clone(), ((v.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<TopN_std_pair_int__std_basic_string_char____std_greater_void__>,
    ) {
        let _a0 = _a0.as_pointer();
        std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::constructor_16(field_ptr!(this, q_), RvalueRef::bind(field_ptr!(_a0 , q_) )) ;
        field!(this, n_).write({ (*_a0.upgrade().deref()).n_ });
    }
}
pub fn split_96(__return: Ptr<CxxVector<Vec<i8>>>, s: LvalueRef<Const<Vec<i8>>>, mut d: i8) {
    let s = s.const_cast();
    object!(v, CxxVector<Vec<i8>>, |v| CxxVector::construct(
        v.clone(),
        ()
    ));
    let is: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
        string_bytes(&(*s.upgrade().deref())),
        (Stream::IN) | Stream::IN,
    )));
    let _dtor_is = DestroyGuard::new(&is);
    {
        let t: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_t = DestroyGuard::new(&t);
        'loop_: while !(*{
            (*is.borrow_mut()).get_line(&mut (*t.borrow_mut()), (d) as u8);
            is.as_pointer()
        }
        .upgrade()
        .deref())
        .is_failed()
        {
            CxxVector::push_back(
                (v.as_pointer()).bind_lvalue(),
                (t.as_pointer()).bind_lvalue_const(),
            );
        }
    }
    CxxVector::construct(__return.clone(), ((v.as_pointer()).bind_rvalue(),));
    return;
}
pub fn trim_97(__return: Ptr<Vec<i8>>, s: ParameterObject<Vec<i8>>) {
    let s = s.as_pointer();
    let sp: Value<FnPtr<fn(u8) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(u8) -> i32>::new(
        |mut c: u8| -> i32 {
            {
                return libcc2rs::ctype::isspace(c as i32);
            }
        },
    )));
    {
        temporary!(__tmp_54: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_53,
                    Constructor::construct(
                        __tmp_53.as_pointer(),
                        ((temporary!(
                            __tmp_54 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay())))
                        ))
                        .bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_55,
                    Constructor::construct(
                        __tmp_55.as_pointer(),
                        ((temporary!(__tmp_56, {
                            temporary!(
                                __tmp_57 =
                                    Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay())))
                            );
                            temporary!(
                                __tmp_58 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (s.decay()).to_last()
                                )))
                            );
                            find_if_not_98(
                                __tmp_56.as_pointer(),
                                ParameterObject::bind(__tmp_57.as_pointer()),
                                ParameterObject::bind(__tmp_58.as_pointer()),
                                { (*sp.borrow()).copy_from() },
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                );
                basic_string_erase_99(
                    __v.as_pointer(),
                    LvalueRef::bind((s).clone()),
                    ParameterObject::bind(__tmp_53.as_pointer()),
                    ParameterObject::bind(__tmp_55.as_pointer()),
                )
            };
        }
    };
    {
        temporary!(__tmp_61: Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_59, Constructor::construct( __tmp_59.as_pointer() , ((temporary!(__tmp_60,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(  { find_if_not_100 (   { basic_string_rbegin_101 ( LvalueRef ::bind ( (s ).clone() ) , ) }   ,   { basic_string_rend_102 ( LvalueRef ::bind ( (s ).clone() ) , ) }   , { (*sp.borrow()) .copy_from()  } , ) }   )))) , __tmp_60.as_pointer() , ) }   )).bind_lvalue_const(),)) );
                temporary!(
                    __tmp_62,
                    Constructor::construct(
                        __tmp_62.as_pointer(),
                        ((temporary!(
                            __tmp_63 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                (s.decay()).to_last()
                            )))
                        ))
                        .bind_lvalue_const(),)
                    )
                );
                basic_string_erase_99(
                    __v.as_pointer(),
                    LvalueRef::bind((s).clone()),
                    ParameterObject::bind(__tmp_59.as_pointer()),
                    ParameterObject::bind(__tmp_62.as_pointer()),
                )
            };
        }
    };
    __return.write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
pub fn balanced_103(s: LvalueRef<Const<Vec<i8>>>) -> bool {
    let s = s.const_cast();
    object!(
        st,
        std_stack_char__std_deque_char__std_allocator_char___::constructor_1()
    );
    let _ = m_104.with(|_| ());
    {
        let __begin1: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay())));
        let __end1: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((s.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Value<i8> = Rc::new(RefCell::new(
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read(),
            ));
            if {
                temporary!(__tmp_69: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                (*temporary!(
                    __tmp_69 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"([{")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref())
                .find_chars(&[{ *c.borrow() }], 0_usize)
                    != usize::MAX
            } {
                {
                    std_stack_char__std_deque_char__std_allocator_char___::push_13(
                        LvalueRef::bind(st.as_pointer()),
                        LvalueRef::bind(c.as_pointer()),
                    )
                };
            } else {
                let it: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_> =
                    Rc::new(RefCell::new({
                        std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::find_61 ( LvalueRef::bind(field_ptr!(m_104.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( c .as_pointer() ) , )
                    }));
                if {
                    temporary!(__tmp_70: Value<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_70 = Rc::new(RefCell::new({
                                std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::end_25 ( LvalueRef::bind(field_ptr!(m_104.with(|v| v.as_pointer()) , __base) ) , )
                            }))
                        );
                        operator_ne_63(
                            LvalueRef::bind(it.as_pointer()),
                            LvalueRef::bind(__tmp_70.as_pointer()),
                        )
                    }
                } {
                    if (   { std_stack_char__std_deque_char__std_allocator_char___::empty ( LvalueRef::bind(st .as_pointer() ) , ) }   ) || (   ( ((  { std_stack_char__std_deque_char__std_allocator_char___::top_11 ( LvalueRef::bind(st .as_pointer() ) , ) }   ).as_pointer().read()) as i32 ) != ( (  *(  * ( { std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1.borrow()  ) as i32 )   ) { return false ;
}
                    ({
                        std_stack_char__std_deque_char__std_allocator_char___::pop(LvalueRef::bind(
                            st.as_pointer(),
                        ))
                    });
                }
            }
        }
    }
    return {
        std_stack_char__std_deque_char__std_allocator_char___::empty(LvalueRef::bind(
            st.as_pointer(),
        ))
    };
}
thread_local!(
    static m_104 : Value<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ > = { let __static: Value<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ > = { let __v: Value<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); { temporary!(__tmp_65: Value<Box<[ (Value<i8>, Value<i8>) ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_64: Value<CxxInitializerList<(Value<i8>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_66: Value<std_hash_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_67: Value<std_equal_to_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_68: Value<CxxAllocator<(Value<i8>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___::constructor_13(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_64 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_65 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(   ')' as i8    )), Rc::new(RefCell::new(   '(' as i8    ))) , (Rc::new(RefCell::new(   ']' as i8    )), Rc::new(RefCell::new(   '[' as i8    ))) , (Rc::new(RefCell::new(   '}' as i8    )), Rc::new(RefCell::new(   '{' as i8    ))) , ] ) ))).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_66 = Rc::new(RefCell::new(<std_hash_char_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_67 = Rc::new(RefCell::new(<std_equal_to_char_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_68 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
__v } ; libcc2rs::register_static_destructor(|| Destructible::destroy(ReferenceBinding::bind_lvalue(m_104.with(Value::clone).as_pointer()))); __static } ;
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut shop, CxxVector<std_shared_ptr_Item_>, |shop| {
        CxxVector::construct(shop, ())
    });
    {
        temporary!(__tmp_73: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<Money > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<std_shared_ptr_Item_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut shop,
            (temporary!(__tmp_71, {
                temporary!(
                    __tmp_72 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_73 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"1.5")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        Money::parse(LvalueRef::bind(__tmp_73.as_pointer()))
                    }))
                );
                make_shared_79(
                    __tmp_71.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"pen"),
                    RvalueRef::bind(__tmp_72.as_pointer()),
                )
            }))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_76: Value<Money > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<std_shared_ptr_Discounted_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<std_shared_ptr_Item_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut shop,
            (temporary!(
                __tmp_74,
                std_shared_ptr_Item_::constructor_12_2(
                    __tmp_74.as_pointer(),
                    RvalueRef::bind(temporary!(__tmp_75, {
                        temporary!(
                            __tmp_76 = Rc::new(RefCell::new({ operator_literal__usd_90(20_u64,) }))
                        );
                        temporary!(__tmp_77 = Rc::new(RefCell::new(15)));
                        make_shared_80(
                            __tmp_75.as_pointer(),
                            Ptr::<i8>::from_string_literal(b"book"),
                            RvalueRef::bind(__tmp_76.as_pointer()),
                            RvalueRef::bind(__tmp_77.as_pointer()),
                        )
                    }))
                )
            ))
            .bind_rvalue(),
        )
    };
    object!(b, Bundle, |b| {
        temporary!(__tmp_78: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Bundle::constructor_1(
            b.clone(),
            ParameterObject::bind(temporary!(
                __tmp_78 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"kit")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
        )
    });
    {
        temporary!(__tmp_80: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = ({
                Bundle::add(
                    LvalueRef::bind(
                        ({
                            Bundle::add(
                                LvalueRef::bind(b.as_pointer()),
                                LvalueRef::bind(
                                    ({
                                        std_shared_ptr_Item_::operator_deref(LvalueRef::bind(
                                            (shop).element(0_usize),
                                        ))
                                    })
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            std_shared_ptr_Item_::operator_deref(LvalueRef::bind(
                                (shop).element(1_usize),
                            ))
                        })
                        .as_pointer(),
                    ),
                )
            })
            .as_pointer();
            temporary!(
                __tmp_79,
                Item::constructor_1(
                    __tmp_79.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_80 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"cup")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                    {
                        let __v: Value<Money> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Money::constructor_2(__v.as_pointer(), 799_i64);
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                )
            );
            Bundle::add(
                LvalueRef::bind(__object),
                LvalueRef::bind(__tmp_79.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_82: Value<std_shared_ptr_Bundle_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<std_shared_ptr_Item_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut shop,
            (temporary!(
                __tmp_81,
                std_shared_ptr_Item_::constructor_12_3(
                    __tmp_81.as_pointer(),
                    RvalueRef::bind(temporary!(__tmp_82, {
                        make_shared_81(__tmp_82.as_pointer(), LvalueRef::bind(b.as_pointer()))
                    }))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let __begin1: Value<RandomAccessIterator<std_shared_ptr_Item_>> =
            Rc::new(RefCell::new((shop).begin()));
        let __end1: Value<RandomAccessIterator<std_shared_ptr_Item_>> =
            Rc::new(RefCell::new((shop).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<std_shared_ptr_Item_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            match (({
                operator_shl_92(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind(
                        ({ std_shared_ptr_Item_::operator_deref(LvalueRef::bind((i).clone())) })
                            .as_pointer(),
                    ),
                )
            })
            .as_pointer(),)
            {
                (__tmp_83,) => {
                    __tmp_83.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            };
        }
    }
    {
        temporary!(__tmp_84: Value<RandomAccessIterator<std_shared_ptr_Item_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<RandomAccessIterator<std_shared_ptr_Item_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_84 = Rc::new(RefCell::new((shop).begin())));
            temporary!(__tmp_85 = Rc::new(RefCell::new((shop).end())));
            sort_105(
                ParameterObject::bind(__tmp_84.as_pointer()),
                ParameterObject::bind(__tmp_85.as_pointer()),
                lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<std_shared_ptr_Item_>,
                     b: LvalueRef<std_shared_ptr_Item_>|
                     -> bool {
                        let a = a.as_pointer();
                        let b = b.as_pointer();
                        return {
                            operator_lt_86(
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (b).clone(),
                                        ))
                                    }))
                                },
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (a).clone(),
                                        ))
                                    }))
                                },
                            )
                        };
                    },
                    |a: LvalueRef<std_shared_ptr_Item_>,
                     b: LvalueRef<Const<std_shared_ptr_Item_>>|
                     -> bool {
                        let a = a.as_pointer();
                        let b = b.const_cast();
                        return {
                            operator_lt_86(
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (b).clone(),
                                        ))
                                    }))
                                },
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (a).clone(),
                                        ))
                                    }))
                                },
                            )
                        };
                    },
                    |a: LvalueRef<Const<std_shared_ptr_Item_>>,
                     b: LvalueRef<std_shared_ptr_Item_>|
                     -> bool {
                        let a = a.const_cast();
                        let b = b.as_pointer();
                        return {
                            operator_lt_86(
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (b).clone(),
                                        ))
                                    }))
                                },
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (a).clone(),
                                        ))
                                    }))
                                },
                            )
                        };
                    },
                    |a: LvalueRef<Const<std_shared_ptr_Item_>>,
                     b: LvalueRef<Const<std_shared_ptr_Item_>>|
                     -> bool {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return {
                            operator_lt_86(
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (b).clone(),
                                        ))
                                    }))
                                },
                                {
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (a).clone(),
                                        ))
                                    }))
                                },
                            )
                        };
                    }
                ),
            )
        }
    };
    {
        temporary!(__tmp_90: Value<Money > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                match (
                    match (
                        {
                            {
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes(
                                            &(*({
                                                Item::name(LvalueRef::bind({
                                                    std_shared_ptr_Item_::operator_arrow(
                                                        LvalueRef::bind((shop).front()),
                                                    )
                                                }))
                                            })
                                            .const_cast()
                                            .upgrade()
                                            .deref()),
                                        ))
                                    });
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.with_flags(Stream::FIXED, Stream::FLOATFIELD)
                                });
                                libcc2rs::cout()
                            }
                        },
                        { SetPrecision(1) },
                    ) {
                        (__tmp_87, mut __tmp_88) => {
                            __tmp_87.with_mut(|__v: &mut Stream| __v.put(__tmp_88));
                            (__tmp_87).clone()
                        }
                    },
                    {
                        {
                            Money::to_f64(LvalueRef::bind(temporary!(
                                __tmp_90 = Rc::new(RefCell::new({
                                    Item::price_virtual(LvalueRef::bind({
                                        std_shared_ptr_Item_::operator_arrow(LvalueRef::bind(
                                            (shop).back(),
                                        ))
                                    }))
                                }))
                            )))
                        }
                    },
                ) {
                    (__tmp_86, mut __tmp_89) => {
                        __tmp_86.with_mut(|__v: &mut Stream| __v.put(__tmp_89));
                    }
                };
                {
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.with_flags(0, Stream::FLOATFIELD));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(
        top,
        TopN_std_pair_int__std_basic_string_char____std_greater_void__::constructor_1(3_usize)
    );
    object!(freq, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_1());
    {
        temporary!(__tmp_91: Value<CxxVector<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxVector<Vec<i8>>> = {
            temporary!(__tmp_92: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_91, {
                temporary!(
                    __tmp_92 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"the cat and the dog and the bird"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                split_96(
                    __tmp_91.as_pointer(),
                    LvalueRef::bind(__tmp_92.as_pointer()),
                    ' ' as i8,
                )
            })
        };
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let w: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            (  { std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(freq .as_pointer() ) , LvalueRef ::bind ( (w ).clone() ) , ) }   ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); }) ;
        }
    }
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        > = Rc::new(RefCell::new({
            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(field_ptr!(freq .as_pointer() , __base) ) , )
        }));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        > = Rc::new(RefCell::new({
            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(field_ptr!(freq .as_pointer() , __base) ) , )
        }));
        'loop_: while {
            operator_ne_73(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let __decomp_106 : Ptr< (Value<Vec<i8>>, Value<i32>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                let w: Ptr<Vec<i8>> = {
                    (*__decomp_106.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                };
                let n: Ptr<i32> = {
                    (*__decomp_106.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                };
                {
                    temporary!(__tmp_93: Value<(Value<i32>, Value<Vec<i8>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_93 = Rc::new(RefCell::new((
                                Rc::new(RefCell::new(n.read())),
                                Rc::new(RefCell::new({ (*w.upgrade().deref()).clone() }))
                            )))
                        );
                        TopN_std_pair_int__std_basic_string_char____std_greater_void__::push(
                            LvalueRef::bind(top.as_pointer()),
                            ParameterObject::bind(__tmp_93.as_pointer()),
                        )
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_94: Value<CxxVector<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxVector<(Value<i32>, Value<Vec<i8>>)>> = temporary!(__tmp_94, {
            TopN_std_pair_int__std_basic_string_char____std_greater_void__::drain(
                LvalueRef::bind(top.as_pointer()),
                __tmp_94.as_pointer(),
            )
        });
        let __begin1: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_107: Ptr<(Value<i32>, Value<Vec<i8>>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let n: Ptr<i32> = {
                (*__decomp_107.upgrade().deref())
                    .get_value::<0>()
                    .as_pointer()
            };
            let w: Ptr<Vec<i8>> = {
                (*__decomp_107.upgrade().deref())
                    .get_value::<1>()
                    .as_pointer()
            };
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(&(*w.upgrade().deref())))
                        });
                    };
                    {
                        let mut __tmp_95 = { n.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_95));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    {
        temporary!(__tmp_100: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_102: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        match (
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('[' as i8));
                                libcc2rs::cout()
                            },
                            {
                                {
                                    let __v: Value<Vec<i8>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        temporary!(
                                            __tmp_100 = Rc::new(RefCell::new({
                                                let mut __bytes = (Ptr::<i8>::from_string_literal(
                                                    b"  padded text \t",
                                                ))
                                                .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            }))
                                        );
                                        trim_97(
                                            __v.as_pointer(),
                                            ParameterObject::bind(__tmp_100.as_pointer()),
                                        )
                                    };
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            },
                        ) {
                            (__tmp_98, mut __tmp_99) => {
                                __tmp_98.with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(&__tmp_99))
                                });
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(']' as i8));
                            libcc2rs::cout()
                        }
                    },
                    {
                        {
                            temporary!(
                                __tmp_102 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"{[()]}")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            );
                            balanced_103(LvalueRef::bind(__tmp_102.as_pointer()))
                        }
                    },
                ) {
                    (__tmp_97, mut __tmp_101) => {
                        __tmp_97.with_mut(|__v: &mut Stream| __v.put(__tmp_101));
                        (__tmp_97).clone()
                    }
                },
                {
                    {
                        temporary!(
                            __tmp_104 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"([)]")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        balanced_103(LvalueRef::bind(__tmp_104.as_pointer()))
                    }
                },
            ) {
                (__tmp_96, mut __tmp_103) => {
                    __tmp_96.with_mut(|__v: &mut Stream| __v.put(__tmp_103));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(byLen, std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1());
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        > = Rc::new(RefCell::new({
            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(field_ptr!(freq .as_pointer() , __base) ) , )
        }));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        > = Rc::new(RefCell::new({
            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(field_ptr!(freq .as_pointer() , __base) ) , )
        }));
        'loop_: while {
            operator_ne_73(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let __decomp_108 : Ptr< (Value<Vec<i8>>, Value<i32>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                let w: Ptr<Vec<i8>> = {
                    (*__decomp_108.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                };
                let n: Ptr<i32> = {
                    (*__decomp_108.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                };
                {
                    temporary!(__tmp_105: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_105 =
                                Rc::new(RefCell::new(((*w.upgrade().deref()).len() - 1) as u64))
                        );
                        std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::emplace_45_unsigned_long_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(byLen .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_105.as_pointer() ) , LvalueRef ::bind ( (w ).clone() ) , )
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    object!(joined, Vec<i8>, |joined| {
        temporary!(__tmp_107: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let _first: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  =   { next_109 (   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind(field_ptr!(byLen .as_pointer() , __base) ) , ) }   , 1_isize , ) }   ;
            let _last: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind(field_ptr!(byLen .as_pointer() , __base) ) , ) }   ;
            temporary!(__tmp_106 = Rc::new(RefCell::new((  *(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_107 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind(field_ptr!(byLen .as_pointer() , __base) ) , ) }   )))) , ) } ) .upgrade().deref()   ).1.borrow()    ).clone())));
            accumulate_110(
                joined.clone(),
                _first,
                _last,
                ParameterObject::bind(__tmp_106.as_pointer()),
                {
                    lambda!(
                        Generic,
                        {},
                        |__return: Ptr<Vec<i8>>,
                         a: ParameterObject<Vec<i8>>,
                         p: LvalueRef<(Value<i32>, Value<Vec<i8>>)>| {
                            let a = a.as_pointer();
                            let p = p.as_pointer();
                            __return.write({
                                let mut __s = {
                                    let mut __tmp2 =
                                        a.with_mut(|__v: &mut Vec<i8>| __v.take_chars());
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b"-"))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars((*(*p.upgrade().deref()).1.borrow()).chars());
                                __s
                            });
                            return;
                        }
                    )
                },
            )
        }
    });
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*joined.borrow()))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(a, std_set_int__std_less_int___std_allocator_int__, |a| {
        temporary!(__tmp_109: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_108: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            a.clone(),
            ParameterObject::bind(temporary!(
                __tmp_108 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_109 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4,]))))
                        .decay(),
                    4
                )))
            )),
        )
    });
    object!(c, std_set_int__std_less_int___std_allocator_int__, |c| {
        temporary!(__tmp_111: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_110: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            c.clone(),
            ParameterObject::bind(temporary!(
                __tmp_110 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_111 = Rc::new(RefCell::new(Box::<[_]>::from([3, 4, 5,]))))
                        .decay(),
                    3
                )))
            )),
        )
    });
    object!(out, CxxVector<i32>, |out| CxxVector::construct(
        out.clone(),
        ()
    ));
    {
        set_symmetric_difference_111(
            {
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(a .as_pointer() , __base) ) , )
            },
            {
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(a .as_pointer() , __base) ) , )
            },
            {
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(c .as_pointer() , __base) ) , )
            },
            {
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(c .as_pointer() , __base) ) , )
            },
            { back_inserter_0(LvalueRef::bind(out.as_pointer())) },
        )
    };
    object!(dq, std_deque_int__std_allocator_int__, |dq| {
        temporary!(__tmp_112: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_deque_int__std_allocator_int__::constructor_5_1(
            dq.clone(),
            { vector_rbegin_112(LvalueRef::bind(out.as_pointer())) },
            { vector_rend_113(LvalueRef::bind(out.as_pointer())) },
            LvalueRef::bind(temporary!(
                __tmp_112 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        temporary!(__tmp_113: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_113 = Rc::new(RefCell::new(0)));
            std_deque_int__std_allocator_int__::push_front_49(
                LvalueRef::bind(dq.as_pointer()),
                RvalueRef::bind(__tmp_113.as_pointer()),
            )
        }
    };
    {
        copy_114(
            { std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(dq.as_pointer())) },
            { std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(dq.as_pointer())) },
            {
                let __v: Value<std_ostream_iterator_int__char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ostream_iterator_int__char__std_char_traits_char__::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(libcc2rs::cout()),
                    Ptr::<i8>::from_string_literal(b" "),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        )
    };
    object!(
        __decomp_115,
        (
            Value<std___cpp2rust_deque_iterator_int__false_>,
            Value<std___cpp2rust_deque_iterator_int__false_>
        ),
        |__decomp_115| ({
            minmax_element_116(
                __decomp_115.clone(),
                { std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(dq.as_pointer())) },
                { std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(dq.as_pointer())) },
            )
        })
    );
    let lo: Ptr<std___cpp2rust_deque_iterator_int__false_> =
        { (*__decomp_115.borrow()).get_value::<0>().as_pointer() };
    let hi: Ptr<std___cpp2rust_deque_iterator_int__false_> =
        { (*__decomp_115.borrow()).get_value::<1>().as_pointer() };
    {
        match (
            {
                let mut __tmp_115 = {
                    ({
                        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                            (lo).clone(),
                        ))
                    })
                    .as_pointer()
                    .read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_115));
                libcc2rs::cout()
            },
            {
                ({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        (hi).clone(),
                    ))
                })
                .as_pointer()
                .read()
            },
        ) {
            (__tmp_114, mut __tmp_116) => {
                __tmp_114.with_mut(|__v: &mut Stream| __v.put(__tmp_116));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_120: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_121: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                {
                    {
                        {
                            match (
                                match (
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                            __v.with_flags(Stream::BOOLALPHA, Stream::BOOLALPHA)
                                        });
                                        libcc2rs::cout()
                                    },
                                    {
                                        {
                                            temporary!(
                                                __tmp_120 =
                                                    Rc::new(RefCell::new((*out.borrow()).begin()))
                                            );
                                            temporary!(
                                                __tmp_121 =
                                                    Rc::new(RefCell::new((*out.borrow()).end()))
                                            );
                                            is_sorted_117(
                                                ParameterObject::bind(__tmp_120.as_pointer()),
                                                ParameterObject::bind(__tmp_121.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_118, mut __tmp_119) => {
                                        __tmp_118.with_mut(|__v: &mut Stream| __v.put(__tmp_119));
                                        (__tmp_118).clone()
                                    }
                                },
                                { SetWidth(8) },
                            ) {
                                (__tmp_117, mut __tmp_122) => {
                                    __tmp_117.with_mut(|__v: &mut Stream| __v.put(__tmp_122));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.with_flags(Stream::HEX, Stream::BASEFIELD)
                                });
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.with_flags(Stream::SHOWBASE, Stream::SHOWBASE)
                            });
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(255));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.with_flags(Stream::DEC, Stream::BASEFIELD)
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn advance_by_118(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    mut n: i64,
    _a2: BidirectionalIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind((it ).clone()) , ) ;
        }
        n.prefix_dec();
    }
    'loop_: while n < 0_i64 {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_dec_8 ( LvalueRef::bind((it ).clone()) , ) ;
        }
        n.prefix_inc();
    }
}
pub fn advance_119(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_118(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag)
    };
}
pub fn next_109(
    it: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    mut n: isize,
) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    let it: Value<
        std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    > = Rc::new(RefCell::new(it));
    {
        advance_119(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn find_if_not_98(
    __return: Ptr<RandomAccessIterator<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    pred: FnPtr<fn(u8) -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(u8) -> i32>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (({
        (*pred.borrow()).call(
            ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read()) as u8,
        )
    }) != 0)
    {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_if_not_100(
    first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    pred: FnPtr<fn(u8) -> i32>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let first: Value<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > = Rc::new(RefCell::new(last));
    let pred: Value<FnPtr<fn(u8) -> i32>> = Rc::new(RefCell::new(pred));
    'loop_: while ({
        operator_ne_2(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) && (({
        (*pred.borrow()) .call (   ((  { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()) as u8   , )
    }) != 0)
    {
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    return (*first.borrow()).clone();
}
pub fn copy_114(
    first: std___cpp2rust_deque_iterator_int__false_,
    last: std___cpp2rust_deque_iterator_int__false_,
    out: std_ostream_iterator_int__char__std_char_traits_char__,
) -> std_ostream_iterator_int__char__std_char_traits_char__ {
    let first: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(last));
    let out: Value<std_ostream_iterator_int__char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    'loop_: while {
        operator_ne_57(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let _value: Ptr<i32> = ({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer();
                std_ostream_iterator_int__char__std_char_traits_char__::operator_assign_3(
                    LvalueRef::bind(
                        ({
                            std_ostream_iterator_int__char__std_char_traits_char__::operator_deref(
                                LvalueRef::bind(out.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(_value),
                )
            };
            std_ostream_iterator_int__char__std_char_traits_char__::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
        }
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return (*out.borrow()).clone();
}
pub fn iter_swap_120(
    a: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    b: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn reverse_95(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
        if Cpp17EqualityComparable::is_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            return;
        }
        {
            temporary!(__tmp_123: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_124: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_123,
                    Constructor::construct(
                        __tmp_123.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_124,
                    Constructor::construct(
                        __tmp_124.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                iter_swap_120(
                    ParameterObject::bind(__tmp_123.as_pointer()),
                    ParameterObject::bind(__tmp_124.as_pointer()),
                )
            }
        };
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn is_sorted_until_121(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
            {
                Constructor::construct(__return.clone(), ((next.as_pointer()).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_sorted_117(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_126: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_127: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_125: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_125, {
                temporary!(
                    __tmp_126,
                    Constructor::construct(
                        __tmp_126.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_127,
                    Constructor::construct(
                        __tmp_127.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                is_sorted_until_121(
                    __tmp_125.as_pointer(),
                    ParameterObject::bind(__tmp_126.as_pointer()),
                    ParameterObject::bind(__tmp_127.as_pointer()),
                )
            }))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn set_symmetric_difference_111(
    first1: std___cpp2rust_tree_iterator_int__true_,
    last1: std___cpp2rust_tree_iterator_int__true_,
    first2: std___cpp2rust_tree_iterator_int__true_,
    last2: std___cpp2rust_tree_iterator_int__true_,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(first1));
    let last1: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(last1));
    let first2: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(first2));
    let last2: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(last2));
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while ({
        operator_ne_75(
            LvalueRef::bind(first1.as_pointer()),
            LvalueRef::bind(last1.as_pointer()),
        )
    }) || ({
        operator_ne_75(
            LvalueRef::bind(first2.as_pointer()),
            LvalueRef::bind(last2.as_pointer()),
        )
    }) {
        if ({
            operator_eq_72(
                LvalueRef::bind(first2.as_pointer()),
                LvalueRef::bind(last2.as_pointer()),
            )
        }) || (({
            operator_ne_75(
                LvalueRef::bind(first1.as_pointer()),
                LvalueRef::bind(last1.as_pointer()),
            )
        }) && ((({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                first1.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first2.as_pointer(),
                ))
            })
            .const_cast()
            .read())))
        {
            {
                let _value: Ptr<i32> = ({
                    std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        first1.as_pointer(),
                    ))
                })
                .const_cast();
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first1.as_pointer(),
            ));
        } else if ({
            operator_eq_72(
                LvalueRef::bind(first1.as_pointer()),
                LvalueRef::bind(last1.as_pointer()),
            )
        }) || ((({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                first2.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first1.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            {
                let _value: Ptr<i32> = ({
                    std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        first2.as_pointer(),
                    ))
                })
                .const_cast();
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first2.as_pointer(),
            ));
        } else {
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first1.as_pointer(),
            ));
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first2.as_pointer(),
            ));
        }
    }
    return (*out.borrow()).clone();
}
pub fn heap_rise_122(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<(Value<i32>, Value<Vec<i8>>)>,
    comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<std_greater_void_> = Rc::new(RefCell::new(comp));
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            std_greater_void_ :: operator_call_1_struct_std_pair_int__class_std_basic_string_char____ref_struct_std_pair_int__class_std_basic_string_char____ref ( LvalueRef::bind(comp .as_pointer() ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new(   parent as isize    )); Subscripting::subscripting(((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , LvalueRef ::bind ( (value ).clone() ) , )
        }) {
            break;
        }
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_128,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_128).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        hole = parent;
    }
    MoveAssignable::move_assign(
        ({
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        })
        .bind_lvalue(),
        ((value).clone()).bind_rvalue(),
    )
    .as_pointer();
}
pub fn heap_adjust_123(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<(Value<i32>, Value<Vec<i8>>)>,
    comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<std_greater_void_> = Rc::new(RefCell::new(comp));
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            std_greater_void_ :: operator_call_1_struct_std_pair_int__class_std_basic_string_char____ref_struct_std_pair_int__class_std_basic_string_char____ref ( LvalueRef::bind(comp .as_pointer() ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new(   child as isize    )); Subscripting::subscripting(((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new(   ( child - 1_i64 ) as isize    )); Subscripting::subscripting(((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , )
        } {
            child.prefix_dec();
        }
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_129,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_129).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_130,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_130).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_131: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_131,
                Constructor::construct(
                    __tmp_131.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_122(
                ParameterObject::bind(__tmp_131.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
                { *comp.borrow() },
            )
        }
    };
}
pub fn push_heap_82(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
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
    if n > 1_isize {
        object!(value, (Value<i32>, Value<Vec<i8>>), |value| {
            Constructor::construct(
                value.clone(),
                (({
                    let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_rvalue(),),
            )
        });
        {
            temporary!(__tmp_132: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_132,
                    Constructor::construct(
                        __tmp_132.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_122(
                    ParameterObject::bind(__tmp_132.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    comp,
                )
            }
        };
    }
}
pub fn pop_heap_83(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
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
    if n > 1_isize {
        object!(value, (Value<i32>, Value<Vec<i8>>), |value| {
            Constructor::construct(
                value.clone(),
                (({
                    let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_rvalue(),),
            )
        });
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_133,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_133).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        {
            temporary!(__tmp_134: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_134,
                    Constructor::construct(
                        __tmp_134.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_123(
                    ParameterObject::bind(__tmp_134.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    comp,
                )
            }
        };
    }
}
pub fn sort_105(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_135: Value<RandomAccessIterator<std_shared_ptr_Item_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_136: Value<RandomAccessIterator<std_shared_ptr_Item_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_135,
                Constructor::construct(
                    __tmp_135.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_136,
                Constructor::construct(
                    __tmp_136.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_124(
                ParameterObject::bind(__tmp_135.as_pointer()),
                ParameterObject::bind(__tmp_136.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn stable_sort_generic_124(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_137: Value<RandomAccessIterator<std_shared_ptr_Item_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<RandomAccessIterator<std_shared_ptr_Item_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_137,
                Constructor::construct(
                    __tmp_137.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_138,
                Constructor::construct(
                    __tmp_138.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<Generic>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<std_shared_ptr_Item_>>,
                 b: LvalueRef<Const<std_shared_ptr_Item_>>|
                 -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .spec::<fn(
                                LvalueRef<Const<std_shared_ptr_Item_>>,
                                LvalueRef<Const<std_shared_ptr_Item_>>,
                            ) -> bool>(3)
                            .call(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn minmax_element_116(
    __return: Ptr<(
        Value<std___cpp2rust_deque_iterator_int__false_>,
        Value<std___cpp2rust_deque_iterator_int__false_>,
    )>,
    first: std___cpp2rust_deque_iterator_int__false_,
    last: std___cpp2rust_deque_iterator_int__false_,
) {
    let first: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(last));
    let low: Value<std___cpp2rust_deque_iterator_int__false_> =
        Rc::new(RefCell::new((*first.borrow()).clone()));
    let high: Value<std___cpp2rust_deque_iterator_int__false_> =
        Rc::new(RefCell::new((*first.borrow()).clone()));
    if {
        operator_eq_56(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(first.as_pointer()));
    if {
        operator_eq_56(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    if (({
        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
            first.as_pointer(),
        ))
    })
    .as_pointer()
    .read())
        < (({
            std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                low.as_pointer(),
            ))
        })
        .as_pointer()
        .read())
    {
        CopyAssignable::copy_assign(
            (low.as_pointer()).bind_lvalue(),
            (first.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
    } else {
        CopyAssignable::copy_assign(
            (high.as_pointer()).bind_lvalue(),
            (first.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
    }
    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(first.as_pointer()));
    'loop_: while {
        operator_ne_57(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            let next: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new((*first.borrow()).clone()));
            std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                next.as_pointer(),
            ));
            if {
                operator_eq_56(
                    LvalueRef::bind(next.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            } {
                if (({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
                    < (({
                        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                            low.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read())
                {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (first.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                } else if !((({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
                    < (({
                        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                            high.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read()))
                {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (first.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                break 'loop_;
            }
            if (({
                std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    next.as_pointer(),
                ))
            })
            .as_pointer()
            .read())
                < (({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
            {
                if (({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        next.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
                    < (({
                        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                            low.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read())
                {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !((({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
                    < (({
                        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                            high.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read()))
                {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (first.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            } else {
                if (({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
                    < (({
                        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                            low.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read())
                {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (first.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !((({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        next.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
                    < (({
                        std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                            high.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read()))
                {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            }
            CopyAssignable::copy_assign(
                (first.as_pointer()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    __return.write((
        Rc::new(RefCell::new({ (*low.borrow()).clone() })),
        Rc::new(RefCell::new({ (*high.borrow()).clone() })),
    ));
    return;
}
pub fn accumulate_93(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut init: Money,
    op: FnPtr<Generic>,
) -> Money {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let op: Value<FnPtr<Generic>> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            init = {
                (*op.borrow())
                    .spec::<fn(
                        Money,
                        LvalueRef<Const<std_unique_ptr_Item__std_default_delete_Item__>>,
                    ) -> Money>(0)
                    .call(
                        init,
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .const_cast(),
                        ),
                    )
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn accumulate_110(
    __return: Ptr<Vec<i8>>,
    first: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    last: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    init: ParameterObject<Vec<i8>>,
    op: FnPtr<Generic>,
) {
    let init = init.as_pointer();
    let first: Value<
        std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    > = Rc::new(RefCell::new(last));
    let op: Value<FnPtr<Generic>> = Rc::new(RefCell::new(op));
    'loop_: while {
        operator_ne_74(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                temporary!(__tmp_140: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_139: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_139,   { temporary!(__tmp_140 = Rc::new(RefCell::new(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ))); (*op.borrow()) .spec::<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<(Value<i32>, Value<Vec<i8>>) >,)>(0) .call ( __tmp_139.as_pointer() , ParameterObject::bind(__tmp_140.as_pointer()) , LvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer() ) , ) }   ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
pub fn exchange_94(object: LvalueRef<bool>, value: RvalueRef<bool>) -> bool {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: bool = object.read();
    object.write(value.read());
    return old;
}
pub fn allocator_allocate_125(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_126(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_unique_ptr_Item__std_default_delete_Item__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_127(
    self_: LvalueRef<CxxAllocator<std_shared_ptr_Item_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_shared_ptr_Item_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_shared_ptr_Item_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_128(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_129(
    self_: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<i32>, Value<Vec<i8>>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_130(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_131(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_132(_a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_Item_>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(16usize as u64)
        as usize;
}
pub fn allocator_max_size_133(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_134(
    _a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_construct_135(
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
pub fn allocator_construct_136(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_137(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_138(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut object: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    args: RvalueRef<std_unique_ptr_Item__std_default_delete_Item__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_unique_ptr_Item__std_default_delete_Item__>();
        std_unique_ptr_Item__std_default_delete_Item__::constructor_6(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_139(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_140(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_Item_>>,
    mut object: Ptr<std_shared_ptr_Item_>,
    args: RvalueRef<std_shared_ptr_Item_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_shared_ptr_Item_>();
        std_shared_ptr_Item_::constructor_11(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_141(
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
pub fn allocator_construct_142(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_destroy_143(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_144(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut object: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_unique_ptr_Item__std_default_delete_Item__ as Destructible>::destroy(LvalueRef::bind(
            (object).clone(),
        ))
    };
}
pub fn allocator_destroy_145(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_Item_>>,
    mut object: Ptr<std_shared_ptr_Item_>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_shared_ptr_Item_ as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
pub fn allocator_destroy_146(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_147(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<i32>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_operator_EqualEqual_148(
    _a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    _a1: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_rbegin_101(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_141: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_141 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_rend_102(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_142: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_142 = Rc::new(RefCell::new(RandomAccessIterator::Vec( self_ .decay() ) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_erase_99(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_144: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_144 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
        ),)
        {
            (__tmp_143,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((first).clone()).bind_lvalue_const(),
                    ((__tmp_143).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize
    };
    {
        let mut __tmp_145 = {
            ({
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((last).clone()).bind_lvalue_const(),
                    ((first).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }) as usize
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(pos, __tmp_145, &[]));
    };
    {
        temporary!(__tmp_146: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(pos as isize));
            Addition::addition(
                __return.clone(),
                (temporary!(
                    __tmp_146 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn stol_89(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol((begin).clone(), after.as_pointer(), base);
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        std::process::abort();
    }
    if (libcc2rs::cpp2rust_errno().read()) == libc::ERANGE {
        std::process::abort();
    }
    let __rhs = saved;
    libcc2rs::cpp2rust_errno().write(__rhs);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value;
}
pub fn vector_rbegin_112(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_147: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_147 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_rend_113(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_148: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_148 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).begin() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    type IndirectionResult = LvalueRef<(Value<i8>, Value<i8>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i8>, Value<i8>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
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
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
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
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_char_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_char_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_deque_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_deque_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_7(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_8(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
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
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Item__std_default_delete_Item__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Item__std_default_delete_Item__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_Item_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_Item_::constructor_11(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_deque_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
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
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_deque_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Item_ {}
libcc2rs::foreign_struct!(std_is_array_Item_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Discounted_ {}
libcc2rs::foreign_struct!(std_is_array_Discounted_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Bundle_ {}
libcc2rs::foreign_struct!(std_is_array_Bundle_);
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Bundle_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Bundle_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Bundle_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Bundle_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Discounted_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Discounted_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Discounted_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Discounted_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Item_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Item_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Bundle__std_default_delete_Bundle__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Discounted__std_default_delete_Discounted__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Item__std_default_delete_Item__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Item__std_default_delete_Item__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = next__91.with(|_| ());
}
