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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { #[offset(0)] #[byte_size(8)] container_ : Ptr< std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ > , }
impl std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { pub  fn constructor_1(this: Ptr<Self>, container: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) { let container = container.as_pointer(); field!(this, container_).write((  container   ).clone() ); } pub fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> LvalueRef<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ > { let this = this.as_pointer(); let value = value.as_pointer();   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::push_back_45 ( LvalueRef::bind(field!(this , container_).cloned() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub fn back_inserter_1 ( container: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) -> std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____{
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false__
{
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = Ptr< std_unique_ptr_int__std_default_delete_int__ > ; type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true__
{
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = Ptr< std_unique_ptr_int__std_default_delete_int__ > ; type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = Ptr< std_unique_ptr_int__std_default_delete_int__ > ; type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = Ptr< std_unique_ptr_int__std_default_delete_int__ > ; type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> >, ) { let base = base.as_pointer(); Constructor::construct( field_ptr!(this, base_) , (((base ).clone()).bind_rvalue(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.const_cast(); return RvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , base_) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> ; type Reference = RvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_ne_2(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ! (   Cpp17EqualityComparable::is_equal((temporary!(__tmp_0,   { std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())   )
    };
}pub fn make_move_iterator_3 ( it : ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______{
    let it = it.as_pointer();
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_2, Constructor::construct( __tmp_2.as_pointer() , (((it ).clone()).bind_rvalue(),)) )) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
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
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std_unique_ptr_int__std_default_delete_int__ as ZeroInitialization>::zero_init(),
            );
            std_unique_ptr_int__std_default_delete_int__::constructor_6(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> Ptr<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___  as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, args_1 : Ptr< i8 > , args_2: RvalueRef<AnyPtr >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >{
    let allocator = allocator.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_1_2(__p.clone(), (args_1 ).clone() , RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, args_3: RvalueRef<Ptr< i32 > >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_2_3(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() ), RvalueRef::bind((args_3 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, args_3: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_2_4(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() ), RvalueRef::bind((args_3 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_10 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_1_5(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_4(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: Ptr<std_unique_ptr_int__std_default_delete_int__>,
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
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: Ptr<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>,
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
                Value<Vec<i8>>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >,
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
            Value<Vec<i8>>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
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
pub fn __cpp2rust_same_allocator_16(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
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
pub fn __cpp2rust_takes_memory_17(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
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
pub fn __cpp2rust_move_allocator_18(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<std_unique_ptr_int__std_default_delete_int__>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___
{}
impl
    std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___
{
    pub fn key(
        value: LvalueRef<
            Const<(
                Value<Vec<i8>>,
                Value<std_unique_ptr_int__std_default_delete_int__>,
            )>,
        >,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut node: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > , allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> >>, ) { let allocator = allocator.const_cast(); field!(this, __node_).write((node ).clone() ); field!(this, __allocator_).write(Ptr::alloc( Default::default() ) ); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)>>::null() ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( field!(this , __node_).cloned() ).is_null() ;
} pub fn value ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(field!(this , __node_).cloned() , value) ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} pub fn __release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > { let this = this.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>::null() ) ;
return node ;
} pub fn key_10_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( ((*field!(this , __node_).cloned() .upgrade().deref()) . value ).0 .as_pointer() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<std_unique_ptr_int__std_default_delete_int__>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<std_unique_ptr_int__std_default_delete_int__>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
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
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>
    {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = Ptr<std_unique_ptr_int__std_default_delete_int__>;
    type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<std_unique_ptr_int__std_default_delete_int__>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<std_unique_ptr_int__std_default_delete_int__>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>> {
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
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_>
    {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = Ptr<std_unique_ptr_int__std_default_delete_int__>;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_sub_19(
    a: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return ((field!(a, __position_).read()).wrapping_sub(field!(b, __position_).read())) as isize;
}
pub fn operator_ne_20(
    a: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_21(
    a: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
impl std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_5_1(this: Ptr<Self>, mut first: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , mut last: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__> >>, ) { let allocator = allocator.const_cast(); field!(this, slots_).write(Ptr::<Ptr< std_unique_ptr_int__std_default_delete_int__ >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() );   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__append_70_class_std_move_iterator_class___gnu_cxx___normal_iterator_class_std_unique_ptr_int__ptr__class_std_vector_class_std_unique_ptr_int_______ ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , ) }   ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____
{
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<std_unique_ptr_int__std_default_delete_int__>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this = this.as_pointer(); return   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) }   ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this = this.const_cast(); return   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) }   ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this = this.as_pointer(); return   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__iterator ( LvalueRef::bind(this.clone()) , field!(this , size_).read() , ) }   ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this = this.const_cast(); return   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__const_iterator ( LvalueRef::bind(this.clone()) , field!(this , size_).read() , ) }   ;
} pub fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let value = value.as_pointer();   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link_back ( LvalueRef::bind(this.clone()) ,   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__new_63_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__delete ( LvalueRef::bind(this.clone()) ,   elem!(field!(this , slots_).cloned() ,   field!(this , first_).read() & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   , ) }   ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while   field!(this , size_).read() > 0_usize   {   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::pop_front ( LvalueRef::bind(this.clone()) , ) }   ;
} } fn __delete ( this: LvalueRef<Self> , mut value : Ptr< std_unique_ptr_int__std_default_delete_int__ > , ) { let this = this.as_pointer();   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) }   ;
} fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(__v.as_pointer(), field!(this , slots_).cloned() , ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) , ( field!(this , first_).read() ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(__v.as_pointer(), field!(this , slots_).cloned() , ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) , ( field!(this , first_).read() ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   field!(this , size_).read() < field!(this , capacity_).read()   { ;
return ;
;
} let mut capacity : usize = if   field!(this , capacity_).read() == 0_usize   { 8_usize } else { ( field!(this , capacity_).read() ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< std_unique_ptr_int__std_default_delete_int__ > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<std_unique_ptr_int__std_default_delete_int__>::null()).collect::<Box<[Ptr< std_unique_ptr_int__std_default_delete_int__ > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   i < field!(this , size_).read()   { 'for_body: { elem!(slots , i ) .write(   elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( i ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   ) ;
} i . prefix_inc () ;
} } field!(this , slots_).cloned() .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< std_unique_ptr_int__std_default_delete_int__ > , ) { let this = this.as_pointer();   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reserve_one ( LvalueRef::bind(this.clone()) , ) }   ;
elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( field!(this , size_).read() ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} fn __new_63_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> Ptr< std_unique_ptr_int__std_default_delete_int__ > { let this = this.as_pointer(); let args = args.as_pointer(); return   { __cpp2rust_new_element_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __append_70_class_std_move_iterator_class___gnu_cxx___normal_iterator_class_std_unique_ptr_int__ptr__class_std_vector_class_std_unique_ptr_int_______ ( this: LvalueRef<Self> , first : std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , last : std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , ) { let this = this.as_pointer(); let first : Value<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >  = Rc::new(RefCell::new(last)) ;
'loop_: while   { operator_ne_2 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   {   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer() ) , ) }   ;
std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ :: operator_inc_9 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , slots_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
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
impl std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(8)]
    pub value: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_>
    {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = Ptr<std_unique_ptr_int__std_default_delete_int__>;
    type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_,
            >,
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
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>
    {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = Ptr<std_unique_ptr_int__std_default_delete_int__>;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_22(
    a: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_23(
    a: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_24(
    a: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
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
pub struct std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____
{
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__> >>, ) { let allocator = allocator.const_cast(); field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() );   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(__v.as_pointer(), field!(field!(this , end_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(__v.as_pointer(), field!(field!(this , end_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(__v.as_pointer(), field!(this , end_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(__v.as_pointer(), field!(this , end_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   field!(this , size_).read() == 0_usize   ;
} pub fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ptr!((field!(field!(this , end_).cloned() , next).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base))) , value) ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let value = value.as_pointer();   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link ( LvalueRef::bind(this.clone()) , field!(this , end_).cloned() , (  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__new_75_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_list_link > = field!(field!(this , end_).cloned() , next).cloned() ;
;
;
'loop_: while  { (link ).clone() } != { field!(this , end_).cloned()  }  { let mut next : Ptr< std___cpp2rust_list_link > = field!(link , next).cloned() ;
;
;
  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base))) , ) }   ;
link = (next ).clone() ;
} ( { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn splice_58 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   { { temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_4: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_62 ( LvalueRef::bind(this.clone()) , (position ).clone() , LvalueRef ::bind ( (other ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   } ;
} } pub fn splice_60 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, mut element : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); if (  { (position . __link_ ).clone() } != { (element . __link_ ).clone() }  ) && (  { (position . __link_ ).clone() } != { field!(element . __link_ , next).cloned()  }  ) {   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__unlink ( LvalueRef::bind((other ).clone()) , (element . __link_ ).clone() , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
} } pub fn splice_62 ( this: LvalueRef<Self> , position : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, first : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , last : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let position : Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ >  = Rc::new(RefCell::new(position)) ;
let first : Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ >  = Rc::new(RefCell::new(last)) ;
if   { operator_eq_22 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { ;
return ;
;
} 'loop_: while   { operator_ne_23 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { let mut link : Ptr< std___cpp2rust_list_link > = { (*first.borrow()) . __link_ .clone() } ;
;
;
std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , (  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__unlink ( LvalueRef::bind((other ).clone()) , (link ).clone() , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
} } fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ > , ) { let this = this.as_pointer();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , end_).cloned() , next) .write( field!(this , end_).cloned() ) ;
field!(field!(this , end_).cloned() , previous) .write( field!(this , end_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __link ( this: LvalueRef<Self> , mut next : Ptr< std___cpp2rust_list_link > , mut link : Ptr< std___cpp2rust_list_link > , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this = this.as_pointer(); field!(link , next) .write( (next ).clone() ) ;
field!(link , previous) .write( field!(next , previous).cloned() ) ;
field!(field!(next , previous).cloned() , next) .write( (link ).clone() ) ;
field!(next , previous) .write( (link ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __unlink ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_list_link > , ) -> Ptr< std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ > { let this = this.as_pointer(); field!(field!(link , previous).cloned() , next) .write( field!(link , next).cloned() ) ;
field!(field!(link , next).cloned() , previous) .write( field!(link , previous).cloned() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>(offset_of_field!(std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base))) ;
} pub fn merge_70_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( this: LvalueRef<Self> , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, compare : FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > , ) { let this = this.as_pointer(); let other = other.as_pointer(); let compare : Value<FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > >  = Rc::new(RefCell::new(compare)) ;
if   this == ( other )   { ;
return ;
;
} let position : Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(this.clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(   { temporary!(__tmp_5 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_ne_24 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_5.as_pointer() ) , ) }   ) && ( ! (   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::empty ( LvalueRef::bind((other ).clone()) , ) }   ) ) } { if   { (*compare.borrow()) .call ( LvalueRef ::bind ( (  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::front_36 ( LvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   { { temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_60 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(position .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (other ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   } ;
} else { std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } { temporary!(__tmp_7: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_58 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (other ).clone() ) , ) }   } ;
} pub fn sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( this: LvalueRef<Self> , compare : FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > , ) { let this = this.as_pointer(); let compare : Value<FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > >  = Rc::new(RefCell::new(compare)) ;
if   field!(this , size_).read() < 2_usize   { ;
return ;
;
} object!(half, std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_2(LvalueRef::bind(field_ptr!(this , allocator_) ))); ;
;
let middle : Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(this.clone()) , ) }   )) ;
;
;
{ let mut i : usize = ( field!(this , size_).read() ) . wrapping_div ( 2_usize ) ;
;
;
'loop_: while   i > 0_usize   { 'for_body: { std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_inc_6 ( LvalueRef::bind(middle .as_pointer() ) , ) ;
} i . prefix_dec () ;
} } { temporary!(__tmp_8: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_62 ( LvalueRef::bind(half .as_pointer() ) , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(half .as_pointer() ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (this ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(middle .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   } ;
let rest : Value<Rest_25 > = Rc::new(RefCell::new(Rest_25 { self_ : (this ).clone() , half : half .as_pointer() , } )) ;
;
let _dtor_rest = DestroyGuard::new(&rest) ;
;
  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(this.clone()) , { (*compare.borrow()) .copy_from()  } , ) }   ;
  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(half .as_pointer() ) , { (*compare.borrow()) .copy_from()  } , ) }   ;
  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::merge_70_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( half .as_pointer() ) , { (*compare.borrow()) .copy_from()  } , ) }   ;
} fn __new_75_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> Ptr< std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ > { let this = this.as_pointer(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} }
impl Destructible for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , end_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_25 { #[offset(0)] #[byte_size(8)] pub self_ : Ptr< std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ > , #[offset(8)] #[byte_size(8)] pub half : Ptr< std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ > , }
impl Destructible for Rest_25 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_10: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_58 ( LvalueRef::bind((field!(this , self_).cloned() ).clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind((field!(this , self_).cloned() ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (field!(this , half).cloned() ).clone() ) , )
            }
        };
    }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_1_2(this: Ptr<Self>, args_0: Ptr< i8 > , args_1: RvalueRef<AnyPtr >, ) { let args_1 = args_1.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() );   { pair_construct_26 ( field_ptr!(this, value) , (args_0 ).clone() , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_1_5(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
std_unique_ptr_int__std_default_delete_int__::construct_1((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())) ;
} ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_2_3(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, args: RvalueRef<Ptr< i32 > >, ) { let key = key.as_pointer(); let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
std_unique_ptr_int__std_default_delete_int__::constructor_3_2((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),  args.read()  ) ;
} ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_2_4(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let key = key.as_pointer(); let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
std_unique_ptr_int__std_default_delete_int__::constructor_6((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()), RvalueRef::bind((args ).clone() )) ;
} ;
} }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (
        Value<Vec<i8>>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    ),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
} }
pub fn __cpp2rust_tree_next_28(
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
pub fn __cpp2rust_tree_previous_29(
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
pub fn __cpp2rust_tree_replace_30(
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
pub fn __cpp2rust_tree_rotate_left_31(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_33(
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
                    __cpp2rust_tree_rotate_left_31((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_32((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_32((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_31((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
pub fn __cpp2rust_tree_is_black_34(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(field!(link, red).read()));
}
pub fn __cpp2rust_tree_erase_35(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if { (link).clone() } == { field!(header, left).cloned() } {
        let __rhs = if { field!(header, left).cloned() } == { field!(header, right).cloned() } {
            (header).clone()
        } else {
            { __cpp2rust_tree_next_28((link).clone()) }
        };
        field!(header, left).write(__rhs);
        if { field!(header, left).cloned() } == { (header).clone() } {
            field!(header, right).write((header).clone());
        }
    } else if { (link).clone() } == { field!(header, right).cloned() } {
        let __rhs = { __cpp2rust_tree_previous_29((link).clone()) };
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((field!(link, left).cloned()).is_null()) || ((field!(link, right).cloned()).is_null()) {
        child = if !((field!(link, left).cloned()).is_null()) {
            field!(link, left).cloned()
        } else {
            field!(link, right).cloned()
        };
        parent = field!(link, parent).cloned();
        was_black = !(field!(link, red).read());
        {
            __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (child).clone())
        };
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
        'loop_: while !((field!(next, left).cloned()).is_null()) {
            next = field!(next, left).cloned();
        }
        child = field!(next, right).cloned();
        was_black = !(field!(next, red).read());
        if { field!(next, parent).cloned() } == { (link).clone() } {
            parent = (next).clone();
        } else {
            parent = field!(next, parent).cloned();
            {
                __cpp2rust_tree_replace_30((header).clone(), (next).clone(), (child).clone())
            };
            field!(next, right).write(field!(link, right).cloned());
            field!(field!(next, right).cloned(), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(field!(link, left).cloned());
        field!(field!(next, left).cloned(), parent).write((next).clone());
        field!(next, red).write(field!(link, red).read());
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { field!(header, parent).cloned() })
        && ({ __cpp2rust_tree_is_black_34((child).clone()) })
    {
        if { (child).clone() } == { field!(parent, left).cloned() } {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, right).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_31((header).clone(), (parent).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            if ({ __cpp2rust_tree_is_black_34(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_34(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_34(field!(sibling, right).cloned()) } {
                field!(field!(sibling, left).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_32((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, right).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_left_31((header).clone(), (parent).clone())
            };
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, left).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_32((header).clone(), (parent).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            if ({ __cpp2rust_tree_is_black_34(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_34(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_34(field!(sibling, left).cloned()) } {
                field!(field!(sibling, right).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_31((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, left).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_right_32((header).clone(), (parent).clone())
            };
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_28 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_28 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_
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
    allocator_: CxxAllocator<(
        Value<Vec<i8>>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn extract_51 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::find_56 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_11 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_36 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_2(__return.clone(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__detach ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , ) }   , LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn insert_52 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ > , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let this = this.as_pointer(); let node = node.as_pointer(); { if   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::empty ( LvalueRef::bind((node ).clone()) , ) }   { __return .write ( std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { position : ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { { (field_ptr!(__return.clone(), position)).write(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , ) }   ) ;
(field_ptr!(__return.clone(), inserted)).write(false ) ;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_3(field_ptr!(__return.clone(), node), RvalueRef::bind((node ).clone() )) ;
} ;
return ;
;
} __return .write ( std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { position : ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this.clone()) , parent ,   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__release ( LvalueRef::bind((node ).clone()) , ) }   , ) } ) , inserted : true , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > { let this = this.as_pointer();   { __cpp2rust_tree_erase_35 ( field!(this , header_).cloned() , (link ).clone() , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_12 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_29 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_33 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_14: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_14,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_14.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base))) , ) }   ;
link = (left ).clone() ;
} } pub fn emplace_45_const_char__ref_arr2arr_nullptr_t ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , args_0 : Ptr< i8 > , args_1: RvalueRef<AnyPtr >, ) { let this = this.as_pointer(); let args_1 = args_1.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_const_char__ref_arr2arr_nullptr_t ( LvalueRef::bind(this.clone()) , (args_0 ).clone() , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   , ) }   ;
return ;
;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_char__ref_arr2arr_nullptr_t ( this: LvalueRef<Const<Self>> , args_0 : Ptr< i8 > , args_1: RvalueRef<AnyPtr >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (args_0 ).clone() , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_ptr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, args_2: RvalueRef<Ptr< i32 > >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, args_2: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___std_unique_ptr_int___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_unique_ptr_int___value_compare {}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ , }
impl std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_16: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( *( *temporary!(__tmp_16,   { std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_16.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::find_56 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_17 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ))); operator_eq_36 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_17.as_pointer() ) , ) }   } { std::process::abort() ;
} return LvalueRef ::bind ( (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn emplace_8_class_std_basic_string_char__class_std_unique_ptr_int__0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer();   { std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_class_std_basic_string_char__class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   ;
return ;
;
} pub fn try_emplace_11_int_ptr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args: RvalueRef<Ptr< i32 > >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer();   { std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_class_std_basic_string_char__int_ptr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
return ;
;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} pub fn insert_or_assign_13_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::find_56 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_18 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ))); operator_ne_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_18.as_pointer() ) , ) }   } { assign!(*(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer()  = RvalueRef(value )) ;
__return .write ( (Rc::new(RefCell::new( { ( *position.borrow()  ).clone() } )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} ( { std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::emplace_8_class_std_basic_string_char__class_std_unique_ptr_int__0 ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_19: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_19 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char__int_ptr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args: RvalueRef<Ptr< i32 > >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_20: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_20 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_ptr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char__class_std_unique_ptr_int_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_21: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_21 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__class_std_unique_ptr_int_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_21.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Shape_ {}
impl std_default_delete_Shape_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Shape>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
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
pub struct std_default_delete_Rect_ {}
impl std_default_delete_Rect_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Rect>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(16usize > 0_usize, "sizeof(T) > 0");;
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
    pub fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut p: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(other, pointer_).write((p).clone());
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Rect>,
}
impl std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Rect>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Rect>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Rect_> =
            Rc::new(RefCell::new(<std_default_delete_Rect_>::default()));
        std_default_delete_Rect_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Shape>,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        mut p: Ptr<Shape>,
        _a1: LvalueRef<std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_>,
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
pub struct std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Shape>,
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Shape>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Shape>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Shape_> =
            Rc::new(RefCell::new(<std_default_delete_Shape_>::default()));
        std_default_delete_Shape_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Shape>) {
        let this = this.as_pointer();
        let mut old: Ptr<Shape> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut p: Ptr<Shape> = field!(this, pointer_).cloned();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(other, pointer_).write((p).clone());
    }
    pub fn __assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Shape>,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_2_3(this: Ptr<Self>, mut _a0: AnyPtr) {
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
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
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
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__swap(
                LvalueRef::bind(field_ptr!(this, data_)),
                LvalueRef::bind(field_ptr!(other, data_)),
            )
        };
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
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Shape>) {
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Rect__std_default_delete_Rect__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_2(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Rect__std_default_delete_Rect__::release(LvalueRef::bind(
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
pub struct std_unique_ptr_Shape__std_default_delete_Shape__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_,
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Shape__std_default_delete_Shape__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Shape> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Shape> {
        let this = this.as_pointer();
        let mut p: Ptr<Shape> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Shape>::null());
        return p;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__swap(
                LvalueRef::bind(field_ptr!(this, data_)),
                LvalueRef::bind(field_ptr!(other, data_)),
            )
        };
    }
}
impl Destructible for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Shape>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) -> LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Shape__std_default_delete_Shape__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_Rect__std_default_delete_Rect__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Rect>) {
        std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Rect__std_default_delete_Rect__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_,
}
impl std_unique_ptr_Rect__std_default_delete_Rect__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Rect> {
        let this = this.as_pointer();
        let mut p: Ptr<Rect> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Rect>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Rect__std_default_delete_Rect__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Rect>::null());
    }
}
pub fn swap_38(
    a: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    b: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_unique_ptr_int__std_default_delete_int__::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
pub fn swap_39(
    a: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    b: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_unique_ptr_Shape__std_default_delete_Shape__::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
pub fn make_unique_40(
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
pub fn make_unique_41(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
pub fn make_unique_42(
    __return: Ptr<std_unique_ptr_Rect__std_default_delete_Rect__>,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_Rect__std_default_delete_Rect__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Rect as ZeroInitialization>::zero_init());
        Rect::constructor_1(__p.clone(), args_0.read(), args_1.read());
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
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_6_1(
        this: Ptr<Self>,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
    }
}
thread_local!(
    static trivial__44: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_optional_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub fn operator_arrow_23(
        this: LvalueRef<Self>,
    ) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        return (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone();
    }
    pub fn operator_deref_25(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_43::value_(field_ptr!(field_ptr!(this, __base), anon_43))).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_45: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_43).write(<anon_43 as ZeroInitialization>::zero_init());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            anon_43::value_(field_ptr!(this, anon_43)),
            RvalueRef::bind((args).clone()),
        );
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(8)]
pub struct anon_43 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub value_: std_unique_ptr_int__std_default_delete_int__,
}
impl anon_43 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_43 {
    fn default() -> Self {
        <anon_43 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_43: anon_43,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {}
impl Destructible
    for std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            {
                <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                    LvalueRef::bind((anon_43::value_(field_ptr!(this, anon_43))).clone()),
                )
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_43)));
    }
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__
{
    #[offset(0)]
    #[byte_size(24)]
    c: CxxVector<std_unique_ptr_int__std_default_delete_int__>,
    #[offset(24)]
    #[byte_size(1)]
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
}
impl std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__ { pub  fn constructor_2(this: Ptr<Self>, compare: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > >>, ) { let compare = compare.const_cast(); CxxVector::construct( field_ptr!(this, c) , ()) ;
field!(this, comp).write((*compare.upgrade().deref()) .copy_from() ); } pub fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >> { let this = this.const_cast(); return LvalueRef ::bind (  { ((*this .upgrade().deref()) . c ).front() }  ) ;
} pub fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this = this.as_pointer(); let value = value.as_pointer(); CxxVector::push_back((field_ptr!(this , c) ).bind_lvalue(), ((value ).clone()).bind_rvalue()) ;
{ temporary!(__tmp_22: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_23: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_22 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_23 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); push_heap_51 ( ParameterObject::bind(__tmp_22.as_pointer()) , ParameterObject::bind(__tmp_23.as_pointer()) , { (*this .upgrade().deref()) . comp .copy_from()  } , ) }   } ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct( field_ptr!(this, c) , ((field_ptr!(_a0 , c) ).bind_rvalue(),)) ;
field!(this, comp).write((*_a0.upgrade().deref()) . comp .move_from() ); } }
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Shape {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Shape>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Shape>),
    pub __destroy: fn(Ptr<Shape>),
    pub area: fn(LvalueRef<Const<Shape>>) -> i32,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub fn area_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().area;
        __f(this)
    }
}
impl Shape {
    fn delete_virtual(__p: Ptr<Shape>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Shape {
    fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        printf!(b"~");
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
#[byte_size(16)]
pub struct Sq {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
    #[offset(8)]
    pub s: i32,
}
impl Sq {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Sq>(c"2Sq"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Sq::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Sq>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Sq {
    fn delete_virtual(__p: Ptr<Sq>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Sq {
    fn destroy_virtual(this: LvalueRef<Sq>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Sq {
    pub fn constructor_1(this: Ptr<Self>, mut s: i32) {
        Shape::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(s);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, s).read() * field!(this, s).read();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(field!(_a0, s).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Sq>) {
        let _a0 = _a0.as_pointer();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write({ (*_a0.upgrade().deref()).s });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Rect {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
    #[offset(8)]
    pub a: i32,
    #[offset(12)]
    pub b: i32,
}
impl Rect {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Rect>(c"4Rect"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Rect>(offset_of_field!(Rect, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Rect>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Rect>(offset_of_field!(Rect, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Rect>(offset_of_field!(Rect, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Rect::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Rect>(offset_of_field!(Rect, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Rect>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Rect {
    fn delete_virtual(__p: Ptr<Rect>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Rect {
    fn destroy_virtual(this: LvalueRef<Rect>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Rect {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        Shape::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rect::__VTABLE_0));
        field!(this, a).write(a);
        field!(this, b).write(b);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, a).read() * field!(this, b).read();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Rect>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rect::__VTABLE_0));
        field!(this, a).write(field!(_a0, a).read());
        field!(this, b).write(field!(_a0, b).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Rect>) {
        let _a0 = _a0.as_pointer();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rect::__VTABLE_0));
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
    }
}
pub fn show_52(c: LvalueRef<Const<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>) {
    let c = c.const_cast();
    {
        let __begin0: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).begin()));
        let __end0: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<std_unique_ptr_int__std_default_delete_int__> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            printf!(
                b"%d ",
                if {
                    std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
                        (p).clone(),
                    ))
                } {
                    ({
                        std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind((p).clone()),
                        )
                    })
                    .as_pointer()
                    .read()
                } else {
                    -1_i32
                }
            );
        }
    }
    printf!(b"\n");
}
pub fn show_53(
    c: LvalueRef<Const<std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >>,
) {
    let c = c.const_cast();
    {
        let __begin0: Value<
            std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_,
        > = Rc::new(RefCell::new({
            std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_20 ( LvalueRef::bind((c ).clone()) , )
        }));
        let __end0: Value<
            std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_,
        > = Rc::new(RefCell::new({
            std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_23 ( LvalueRef::bind((c ).clone()) , )
        }));
        'loop_: while {
            operator_ne_20(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        } {
            'for_body: {
                let p : Ptr< std_unique_ptr_int__std_default_delete_int__ > = (  { std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) }   ).const_cast() ;
                printf!(
                    b"%d ",
                    if {
                        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
                            (p).clone(),
                        ))
                    } {
                        ({
                            std_unique_ptr_int__std_default_delete_int__::operator_deref(
                                LvalueRef::bind((p).clone()),
                            )
                        })
                        .as_pointer()
                        .read()
                    } else {
                        -1_i32
                    }
                );
            }
            std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_inc_7 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
}
pub fn show_54(
    c: LvalueRef<Const<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >>,
) {
    let c = c.const_cast();
    {
        let __begin0: Value<
            std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_,
        > = Rc::new(RefCell::new({
            std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_20 ( LvalueRef::bind((c ).clone()) , )
        }));
        let __end0: Value<
            std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_,
        > = Rc::new(RefCell::new({
            std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_23 ( LvalueRef::bind((c ).clone()) , )
        }));
        'loop_: while {
            operator_ne_23(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        } {
            'for_body: {
                let p : Ptr< std_unique_ptr_int__std_default_delete_int__ > = (  { std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) }   ).const_cast() ;
                printf!(
                    b"%d ",
                    if {
                        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
                            (p).clone(),
                        ))
                    } {
                        ({
                            std_unique_ptr_int__std_default_delete_int__::operator_deref(
                                LvalueRef::bind((p).clone()),
                            )
                        })
                        .as_pointer()
                        .read()
                    } else {
                        -1_i32
                    }
                );
            }
            std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_inc_6 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        v,
        CxxVector<std_unique_ptr_int__std_default_delete_int__>,
        |v| CxxVector::construct(v.clone(), ())
    );
    {
        temporary!(__tmp_25: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..7).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_24: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<i32>> = temporary!(
            __tmp_24 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_25 = Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 3, 8, 1, 8, 2,])))
                )
                .decay(),
                7
            )))
        );
        let __begin1: Value<Ptr<i32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<i32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Value<i32> = Rc::new(RefCell::new((*__begin1.borrow()).read()));
            {
                temporary!(__tmp_26: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back(
                    (v.as_pointer()).bind_lvalue(),
                    (temporary!(__tmp_26, {
                        make_unique_40(__tmp_26.as_pointer(), LvalueRef::bind(i.as_pointer()))
                    }))
                    .bind_rvalue(),
                )
            };
        }
    }
    let less: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(FnPtr::<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >::new(
        |a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
         b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>|
         -> bool {
            {
                let a = a.const_cast();
                let b = b.const_cast();
                return {
                    ({
                        std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind((a).clone()),
                        )
                    })
                    .as_pointer()
                    .read()
                } < {
                    ({
                        std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind((b).clone()),
                        )
                    })
                    .as_pointer()
                    .read()
                };
            }
        },
    )));
    {
        temporary!(__tmp_27: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_27 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_28 = Rc::new(RefCell::new((*v.borrow()).end())));
            sort_55(
                ParameterObject::bind(__tmp_27.as_pointer()),
                ParameterObject::bind(__tmp_28.as_pointer()),
                { (*less.borrow()).copy_from() },
            )
        }
    };
    {
        show_52(LvalueRef::bind(v.as_pointer()))
    };
    {
        temporary!(__tmp_31: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range((v .as_pointer() ).bind_lvalue(), (temporary!(__tmp_29, Constructor::construct( __tmp_29.as_pointer() , ((temporary!(__tmp_30,   { temporary!(__tmp_31 = Rc::new(RefCell::new(( *v.borrow()  ).begin() ))); temporary!(__tmp_32 = Rc::new(RefCell::new(( *v.borrow()  ).end() ))); unique_56 ( __tmp_30.as_pointer() , ParameterObject::bind(__tmp_31.as_pointer()) , ParameterObject::bind(__tmp_32.as_pointer()) , FnPtr::<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool >::new ( | a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, | -> bool { { let a = a.const_cast(); let b = b.const_cast(); return  {  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer().read()   } == {  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((b ).clone()) , ) }   ).as_pointer().read()   }  ;
} } ) , ) }   )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_33, Constructor::construct( __tmp_33.as_pointer() , ((({ Rc::new(RefCell::new(( *v.borrow()  ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        show_52(LvalueRef::bind(v.as_pointer()))
    };
    {
        temporary!(__tmp_36: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range((v .as_pointer() ).bind_lvalue(), (temporary!(__tmp_34, Constructor::construct( __tmp_34.as_pointer() , ((temporary!(__tmp_35,   { temporary!(__tmp_36 = Rc::new(RefCell::new(( *v.borrow()  ).begin() ))); temporary!(__tmp_37 = Rc::new(RefCell::new(( *v.borrow()  ).end() ))); remove_if_57 ( __tmp_35.as_pointer() , ParameterObject::bind(__tmp_36.as_pointer()) , ParameterObject::bind(__tmp_37.as_pointer()) , FnPtr::<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool >::new ( | p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, | -> bool { { let p = p.const_cast(); return   ((  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) }   ).as_pointer().read()) == 3   ;
} } ) , ) }   )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_38, Constructor::construct( __tmp_38.as_pointer() , ((({ Rc::new(RefCell::new(( *v.borrow()  ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        show_52(LvalueRef::bind(v.as_pointer()))
    };
    {
        temporary!(__tmp_39: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_39 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_40, {
                    let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                    Addition::addition(
                        __tmp_40.as_pointer(),
                        (temporary!(__tmp_41 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_42 = Rc::new(RefCell::new((*v.borrow()).end())));
                rotate_58(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_39.as_pointer()),
                    ParameterObject::bind(__tmp_40.as_pointer()),
                    ParameterObject::bind(__tmp_42.as_pointer()),
                )
            };
        }
    };
    {
        show_52(LvalueRef::bind(v.as_pointer()))
    };
    {
        temporary!(__tmp_43: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_43 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_44 = Rc::new(RefCell::new((*v.borrow()).end())));
            make_heap_59(
                ParameterObject::bind(__tmp_43.as_pointer()),
                ParameterObject::bind(__tmp_44.as_pointer()),
                { (*less.borrow()).copy_from() },
            )
        }
    };
    {
        temporary!(__tmp_45: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_45 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_46 = Rc::new(RefCell::new((*v.borrow()).end())));
            pop_heap_60(
                ParameterObject::bind(__tmp_45.as_pointer()),
                ParameterObject::bind(__tmp_46.as_pointer()),
                { (*less.borrow()).copy_from() },
            )
        }
    };
    printf!(
        b"%d\n",
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*v.borrow()).back()
            }))
        })
        .as_pointer()
        .read()
    );
    {
        temporary!(__tmp_49: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_47,
                Constructor::construct(
                    __tmp_47.as_pointer(),
                    ((temporary!(__tmp_48, {
                        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                        Addition::addition(
                            __tmp_48.as_pointer(),
                            (temporary!(__tmp_49 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_50, {
                temporary!(__tmp_51 = Rc::new(RefCell::new(42)));
                make_unique_41(
                    __tmp_50.as_pointer(),
                    RvalueRef::bind(__tmp_51.as_pointer()),
                )
            }))
            .bind_rvalue(),
        )
    };
    {
        show_52(LvalueRef::bind(v.as_pointer()))
    };
    object!(d,  std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  , |d| { temporary!(__tmp_52: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_53: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_54: Value<CxxAllocator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_5_1(d.clone(),   { temporary!(__tmp_52 = Rc::new(RefCell::new(( *v.borrow()  ).begin() ))); make_move_iterator_3 ( ParameterObject::bind(__tmp_52.as_pointer()) , ) }   ,   { temporary!(__tmp_53 = Rc::new(RefCell::new(( *v.borrow()  ).end() ))); make_move_iterator_3 ( ParameterObject::bind(__tmp_53.as_pointer()) , ) }   , LvalueRef::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        show_53(LvalueRef::bind(d.as_pointer()))
    };
    {
        show_52(LvalueRef::bind(v.as_pointer()))
    };
    object!(l, std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_1());
    {
        move_61(
            {
                std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(d .as_pointer() ) , )
            },
            {
                std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(d .as_pointer() ) , )
            },
            { back_inserter_1(LvalueRef::bind(l.as_pointer())) },
        )
    };
    {
        std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(l .as_pointer() ) , { (*less.borrow()) .copy_from()  } , )
    };
    {
        show_54(LvalueRef::bind(l.as_pointer()))
    };
    object!(m, std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_1());
    {
        temporary!(__tmp_55: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let _other: Ptr< std_unique_ptr_int__std_default_delete_int__ >  = (  { std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::front_36 ( LvalueRef::bind(l .as_pointer() ) , ) }   ).as_pointer() ;
            assign!(*(  { temporary!(__tmp_55 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ :: operator_index_5 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_55.as_pointer() ) , ) }   ).as_pointer()  = RvalueRef(*_other))
        }
    };
    {
        temporary!(__tmp_56: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_56 = Rc::new(RefCell::new(Ptr::<()>::null().to_any())));
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::emplace_45_const_char__ref_arr2arr_nullptr_t ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef ::bind ( __tmp_56.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_57 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                temporary!(__tmp_58 = Rc::new(RefCell::new(Ptr::alloc(7))));
                std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::try_emplace_11_int_ptr ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_57.as_pointer() ) , RvalueRef ::bind ( __tmp_58.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_59: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __object = m.as_pointer();
                temporary!(
                    __tmp_59 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                temporary!(__tmp_60, {
                    temporary!(__tmp_61 = Rc::new(RefCell::new(9)));
                    make_unique_41(
                        __tmp_60.as_pointer(),
                        RvalueRef::bind(__tmp_61.as_pointer()),
                    )
                });
                std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::insert_or_assign_13_class_std_unique_ptr_int_ ( LvalueRef::bind(__object) , __v.as_pointer() , RvalueRef ::bind ( __tmp_59.as_pointer() ) , RvalueRef ::bind ( __tmp_60.as_pointer() ) , )
            };
        }
    };
    {
        let __begin1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )) ;
        let __end1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )) ;
        'loop_: while {
            operator_ne_37(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let __decomp_62 : Ptr< (Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                let k: Ptr<Vec<i8>> = {
                    (*__decomp_62.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                };
                let p: Ptr<std_unique_ptr_int__std_default_delete_int__> = {
                    (*__decomp_62.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                };
                printf!(
                    b"%s=%d ",
                    k.decay(),
                    ({
                        std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind((p).clone()),
                        )
                    })
                    .as_pointer()
                    .read()
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(node,  std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  , |node| { temporary!(__tmp_62: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_62 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::extract_51 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , node.clone() , LvalueRef ::bind ( __tmp_62.as_pointer() ) , ) }    });
    match ((  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::key_10_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( LvalueRef::bind(node .as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_63,) => { {let __s = (Ptr::<i8 >::from_string_literal(b"z" ) ).to_c_bytes(); __tmp_63.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));} } } ;
    {
        temporary!(__tmp_64: Value<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_64, {
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::insert_52 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __tmp_64.as_pointer() , RvalueRef ::bind ( node .as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d %zu\n" ,  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((  { temporary!(__tmp_65 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"z" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::at_6 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_65.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer().read()  ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )
    };
    object!(
        shapes,
        CxxVector<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |shapes| CxxVector::construct(shapes.clone(), ())
    );
    CxxVector::emplace_back(
        (shapes.as_pointer()).bind_lvalue(),
        (<RvalueRef<Ptr<Sq>>>::bind(
            (Rc::new(RefCell::new({
                let __p = Ptr::alloc(<Sq as ZeroInitialization>::zero_init());
                Sq::constructor_1(__p.clone(), 3);
                __p
            })))
            .as_pointer(),
        ),),
    );
    {
        temporary!(__tmp_68: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std_unique_ptr_Rect__std_default_delete_Rect__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<std_unique_ptr_Shape__std_default_delete_Shape__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (shapes.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_66,
                std_unique_ptr_Shape__std_default_delete_Shape__::constructor_7_2(
                    __tmp_66.as_pointer(),
                    RvalueRef::bind(temporary!(__tmp_67, {
                        temporary!(__tmp_68 = Rc::new(RefCell::new(2)));
                        temporary!(__tmp_69 = Rc::new(RefCell::new(5)));
                        make_unique_42(
                            __tmp_67.as_pointer(),
                            RvalueRef::bind(__tmp_68.as_pointer()),
                            RvalueRef::bind(__tmp_69.as_pointer()),
                        )
                    }))
                )
            ))
            .bind_rvalue(),
        )
    };
    CxxVector::emplace_back(
        (shapes.as_pointer()).bind_lvalue(),
        (<RvalueRef<Ptr<Sq>>>::bind(
            (Rc::new(RefCell::new({
                let __p = Ptr::alloc(<Sq as ZeroInitialization>::zero_init());
                Sq::constructor_1(__p.clone(), 1);
                __p
            })))
            .as_pointer(),
        ),),
    );
    {
        temporary!(__tmp_70: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_70 = Rc::new(RefCell::new((*shapes.borrow()).begin())));
            temporary!(__tmp_71 = Rc::new(RefCell::new((*shapes.borrow()).end())));
            stable_sort_generic_63(
                ParameterObject::bind(__tmp_70.as_pointer()),
                ParameterObject::bind(__tmp_71.as_pointer()),
                lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
                     b: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>|
                     -> bool {
                        let a = a.as_pointer();
                        let b = b.as_pointer();
                        return {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((a).clone()),
                                    )
                                }))
                            }
                        } < {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((b).clone()),
                                    )
                                }))
                            }
                        };
                    },
                    |a: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
                     b: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>|
                     -> bool {
                        let a = a.as_pointer();
                        let b = b.const_cast();
                        return {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((a).clone()),
                                    )
                                }))
                            }
                        } < {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((b).clone()),
                                    )
                                }))
                            }
                        };
                    },
                    |a: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                     b: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>|
                     -> bool {
                        let a = a.const_cast();
                        let b = b.as_pointer();
                        return {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((a).clone()),
                                    )
                                }))
                            }
                        } < {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((b).clone()),
                                    )
                                }))
                            }
                        };
                    },
                    |a: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                     b: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>|
                     -> bool {
                        let a = a.const_cast();
                        let b = b.const_cast();
                        return {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((a).clone()),
                                    )
                                }))
                            }
                        } < {
                            {
                                Shape::area_virtual(LvalueRef::bind({
                                    std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                        LvalueRef::bind((b).clone()),
                                    )
                                }))
                            }
                        };
                    }
                ),
            )
        }
    };
    {
        temporary!(__tmp_72: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            temporary!(__tmp_72 = Rc::new(RefCell::new((*shapes.borrow()).begin())));
            temporary!(__tmp_73 = Rc::new(RefCell::new((*shapes.borrow()).end())));
            accumulate_64(
                ParameterObject::bind(__tmp_72.as_pointer()),
                ParameterObject::bind(__tmp_73.as_pointer()),
                0,
                lambda!(Generic, {}, |mut n: i32,
                                      s: LvalueRef<
                    std_unique_ptr_Shape__std_default_delete_Shape__,
                >|
                 -> i32 {
                    let s = s.as_pointer();
                    return { n * 10 } + {
                        {
                            Shape::area_virtual(LvalueRef::bind({
                                std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                    LvalueRef::bind((s).clone()),
                                )
                            }))
                        }
                    };
                }),
            )
        })
    };
    object!(
        it,
        RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |it| {
            temporary!(__tmp_74: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_75: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_74 = Rc::new(RefCell::new((*shapes.borrow()).begin())));
                temporary!(__tmp_75 = Rc::new(RefCell::new((*shapes.borrow()).end())));
                partition_65(
                    it.clone(),
                    ParameterObject::bind(__tmp_74.as_pointer()),
                    ParameterObject::bind(__tmp_75.as_pointer()),
                    lambda!(Generic, {}, |s: LvalueRef<
                        std_unique_ptr_Shape__std_default_delete_Shape__,
                    >|
                     -> bool {
                        let s = s.as_pointer();
                        return ({
                            Shape::area_virtual(LvalueRef::bind({
                                std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                                    LvalueRef::bind((s).clone()),
                                )
                            }))
                        }) > 5;
                    }),
                )
            }
        }
    );
    {
        temporary!(__tmp_76: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            (shapes.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_76,
                Constructor::construct(
                    __tmp_76.as_pointer(),
                    ((it.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_77,
                Constructor::construct(
                    __tmp_77.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*shapes.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    printf!(b" %zu\n", (*shapes.borrow()).size());
    let cmp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(FnPtr::<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >::new(
        |a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
         b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>|
         -> bool {
            {
                let a = a.const_cast();
                let b = b.const_cast();
                return {
                    ({
                        std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind((a).clone()),
                        )
                    })
                    .as_pointer()
                    .read()
                } > {
                    ({
                        std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind((b).clone()),
                        )
                    })
                    .as_pointer()
                    .read()
                };
            }
        },
    )));
    object!(q, std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::constructor_2(LvalueRef::bind(cmp .as_pointer() )));
    {
        temporary!(__tmp_79: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = q.as_pointer();
            temporary!(__tmp_78, {
                temporary!(__tmp_79 = Rc::new(RefCell::new(4)));
                make_unique_41(
                    __tmp_78.as_pointer(),
                    RvalueRef::bind(__tmp_79.as_pointer()),
                )
            });
            std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::push_18 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_78.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_81: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = q.as_pointer();
            temporary!(__tmp_80, {
                temporary!(__tmp_81 = Rc::new(RefCell::new(2)));
                make_unique_41(
                    __tmp_80.as_pointer(),
                    RvalueRef::bind(__tmp_81.as_pointer()),
                )
            });
            std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::push_18 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_80.as_pointer() ) , )
        }
    };
    printf!( b"%d\n" ,  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((  { std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::top ( LvalueRef::bind(q .as_pointer() ) , ) }   ).const_cast() ) , ) }   ).as_pointer().read()  );
    object!(
        o,
        std_optional_std_unique_ptr_int__std_default_delete_int___,
        |o| {
            temporary!(__tmp_83: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_82: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_6_1(
                o.clone(),
                RvalueRef::bind(temporary!(__tmp_82, {
                    temporary!(__tmp_83 = Rc::new(RefCell::new(6)));
                    make_unique_41(
                        __tmp_82.as_pointer(),
                        RvalueRef::bind(__tmp_83.as_pointer()),
                    )
                })),
            )
        }
    );
    object!(
        taken,
        std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
            ({
                std_optional_std_unique_ptr_int__std_default_delete_int___::operator_deref_25(
                    LvalueRef::bind(o.as_pointer()),
                )
            })
            .as_pointer()
        ))
    );
    printf!(
        b"%d %d\n",
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                taken.as_pointer(),
            ))
        })
        .as_pointer()
        .read(),
        (({
            std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind({
                std_optional_std_unique_ptr_int__std_default_delete_int___::operator_arrow_23(
                    LvalueRef::bind(o.as_pointer()),
                )
            }))
        })
        .is_null()) as i32
    );
    object!(
        mut nested,
        CxxVector<CxxVector<std_unique_ptr_int__std_default_delete_int__>>,
        |nested| CxxVector::construct(nested, (2_usize,))
    );
    CxxVector::push_back(
        ((nested).element(0_usize)).bind_lvalue(),
        (taken.as_pointer()).bind_rvalue(),
    );
    CxxVector::resize(&mut nested, 10_usize);
    printf!(
        b"%d\n",
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*(nested).element(0_usize).upgrade().deref()).element(0_usize)
            }))
        })
        .as_pointer()
        .read()
    );
    0
}pub fn move_61 ( first : std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ , last : std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ , out : std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ , ) -> std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____{
    let first: Value<
        std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_,
    > = Rc::new(RefCell::new(last));
    let out : Value<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ >  = Rc::new(RefCell::new(out)) ;
    'loop_: while {
        operator_ne_21(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let _value: Ptr< std_unique_ptr_int__std_default_delete_int__ >  = (  { std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer() ;
                std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ :: operator_assign_3 ( LvalueRef::bind((  { std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
        std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    return (*out.borrow()).clone();
}
pub fn iter_swap_66(
    a: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    b: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        swap_38(
            LvalueRef::bind(
                (Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind(
                (Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer(),
            ),
        )
    };
}
pub fn iter_swap_67(
    a: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    b: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        swap_39(
            LvalueRef::bind(
                (Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind(
                (Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer(),
            ),
        )
    };
}
pub fn remove_if_57(
    __return: Ptr<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    pred: FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>) -> bool>,
    > = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(
        out,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |out| Constructor::construct(out.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                (*pred.borrow()).call(LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ))
            }) {
                assign!(
                    *(Indirection::indirection((out.as_pointer()).bind_lvalue_const()))
                        .as_pointer() = RvalueRef(
                        *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                    )
                );
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn unique_56(
    __return: Ptr<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    pred: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(pred));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        out,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |out| Constructor::construct(out.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                (*pred.borrow()).call(
                    LvalueRef::bind(
                        (Indirection::indirection((out.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            }) {
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue()).as_pointer();
                if NotEqualComparable::is_not_equal(
                    (out.as_pointer()).bind_lvalue_const(),
                    ((first).clone()).bind_lvalue_const(),
                ) {
                    assign!(
                        *(Indirection::indirection((out.as_pointer()).bind_lvalue_const()))
                            .as_pointer() = RvalueRef(
                            *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer()
                        )
                    );
                }
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue()).as_pointer();
    Constructor::construct(__return.clone(), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn rotate_58(
    __return: Ptr<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    middle: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((middle).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal(
        ((middle).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(
        write,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |write| Constructor::construct(write.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    object!(
        next_read,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |next_read| Constructor::construct(
            next_read.clone(),
            (((first).clone()).bind_lvalue_const(),)
        )
    );
    {
        object!(
            read,
            RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
            |read| Constructor::construct(read.clone(), (((middle).clone()).bind_lvalue_const(),))
        );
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
                    temporary!(__tmp_84: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_85: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_84,
                            Constructor::construct(
                                __tmp_84.as_pointer(),
                                ((write.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_85,
                            Constructor::construct(
                                __tmp_85.as_pointer(),
                                ((read.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_66(
                            ParameterObject::bind(__tmp_84.as_pointer()),
                            ParameterObject::bind(__tmp_85.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue()).as_pointer();
            }
            PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    object!(
        result,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |result| Constructor::construct(
            result.clone(),
            ((write.as_pointer()).bind_lvalue_const(),)
        )
    );
    'loop_: while NotEqualComparable::is_not_equal(
        (write.as_pointer()).bind_lvalue_const(),
        (next_read.as_pointer()).bind_lvalue_const(),
    ) {
        object!(
            next_middle,
            RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
            |next_middle| Constructor::construct(
                next_middle.clone(),
                ((next_read.as_pointer()).bind_lvalue_const(),)
            )
        );
        CopyAssignable::copy_assign(
            (next_read.as_pointer()).bind_lvalue(),
            (write.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        {
            object!(
                read,
                RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
                |read| Constructor::construct(
                    read.clone(),
                    ((next_middle.as_pointer()).bind_lvalue_const(),)
                )
            );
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
                        temporary!(__tmp_86: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_87: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_86,
                                Constructor::construct(
                                    __tmp_86.as_pointer(),
                                    ((write.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_87,
                                Constructor::construct(
                                    __tmp_87.as_pointer(),
                                    ((read.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_66(
                                ParameterObject::bind(__tmp_86.as_pointer()),
                                ParameterObject::bind(__tmp_87.as_pointer()),
                            )
                        }
                    };
                    PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue())
                        .as_pointer();
                }
                PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
    }
    Constructor::construct(
        __return.clone(),
        ((result.as_pointer()).bind_lvalue_const(),),
    );
    return;
}
pub fn partition_65(
    __return: Ptr<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    pred: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<Generic>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && ({
        (*pred.borrow())
            .spec::<fn(LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>) -> bool>(0)
            .call(LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ))
    }) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(
        it,
        RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |it| Constructor::construct(it.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                (*pred.borrow()) .spec::<fn(LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__ >,) -> bool >(0) .call ( LvalueRef ::bind ( (Indirection::indirection((it .as_pointer() ).bind_lvalue_const())).as_pointer() ) , )
            } {
                {
                    temporary!(__tmp_88: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_89: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_88,
                            Constructor::construct(
                                __tmp_88.as_pointer(),
                                (((first).clone()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_89,
                            Constructor::construct(
                                __tmp_89.as_pointer(),
                                ((it.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_67(
                            ParameterObject::bind(__tmp_88.as_pointer()),
                            ParameterObject::bind(__tmp_89.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn heap_rise_68(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            (*comp.borrow()).call(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = parent;
    }
    assign!(
        *{
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        } = RvalueRef(value)
    );
}
pub fn heap_rise_69(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            (*comp.borrow()).call(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = parent;
    }
    assign!(
        *{
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        } = RvalueRef(value)
    );
}
pub fn heap_adjust_70(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            (*comp.borrow()).call(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        } {
            child.prefix_dec();
        }
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_90: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_90,
                Constructor::construct(
                    __tmp_90.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_69(
                ParameterObject::bind(__tmp_90.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn push_heap_51(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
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
        object!(
            value,
            std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind({
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }))
        );
        {
            temporary!(__tmp_91: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_91,
                    Constructor::construct(
                        __tmp_91.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_68(
                    ParameterObject::bind(__tmp_91.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    { (*comp.borrow()).copy_from() },
                )
            }
        };
    }
}
pub fn pop_heap_60(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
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
        object!(
            value,
            std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind({
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }))
        );
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        {
            temporary!(__tmp_92: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_92,
                    Constructor::construct(
                        __tmp_92.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_70(
                    ParameterObject::bind(__tmp_92.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    { (*comp.borrow()).copy_from() },
                )
            }
        };
    }
}
pub fn make_heap_59(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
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
        let mut i: isize = n / 2_isize;
        'loop_: while i > 0_isize {
            i.prefix_dec();
            object!(
                value,
                std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }))
            );
            {
                temporary!(__tmp_93: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_93,
                        Constructor::construct(
                            __tmp_93.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_70(
                        ParameterObject::bind(__tmp_93.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                        { (*comp.borrow()).copy_from() },
                    )
                }
            };
        }
    }
}
pub fn sort_55(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
                LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_94: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_94,
                Constructor::construct(
                    __tmp_94.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_95,
                Constructor::construct(
                    __tmp_95.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new((*comp.borrow()).copy_from()))).as_pointer())
                .bind_parameter_object(),
        )
    };
}
pub fn stable_sort_generic_63(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_96: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_96,
                Constructor::construct(
                    __tmp_96.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_97,
                Constructor::construct(
                    __tmp_97.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<Generic>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                 b: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>|
                 -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .spec::<fn(
                                LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                                LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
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
pub fn accumulate_64(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut init: i32,
    op: FnPtr<Generic>,
) -> i32 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let op: Value<FnPtr<Generic>> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            init = {
                (*op.borrow()) .spec::<fn(i32 ,LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__ >,) -> i32 >(0) .call ( init , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , )
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn allocator_allocate_71(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_unique_ptr_int__std_default_delete_int__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_72(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_unique_ptr_Shape__std_default_delete_Shape__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_73(
    self_: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<CxxVector<std_unique_ptr_int__std_default_delete_int__>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__> > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_max_size_74(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_75(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_76(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_construct_77(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut object: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p =
            ((object).to_any()).reinterpret_cast::<std_unique_ptr_int__std_default_delete_int__>();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_78(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut object: Ptr<std_unique_ptr_Shape__std_default_delete_Shape__>,
    args: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_unique_ptr_Shape__std_default_delete_Shape__>();
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_6(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_79(
    _a0: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: Ptr<CxxVector<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<CxxVector<std_unique_ptr_int__std_default_delete_int__>>();
        CxxVector::construct(__p.clone(), ());
        __p
    };
}
pub fn allocator_construct_80(
    _a0: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: Ptr<CxxVector<std_unique_ptr_int__std_default_delete_int__>>,
    args: RvalueRef<CxxVector<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<CxxVector<std_unique_ptr_int__std_default_delete_int__>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_destroy_81(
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
pub fn allocator_destroy_82(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut object: Ptr<std_unique_ptr_Shape__std_default_delete_Shape__>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_unique_ptr_Shape__std_default_delete_Shape__ as Destructible>::destroy(
            LvalueRef::bind((object).clone()),
        )
    };
}
pub fn allocator_destroy_83(
    _a0: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: Ptr<CxxVector<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn pair_construct_26(
    __return: Ptr<(
        Value<Vec<i8>>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
    first: Ptr<i8>,
    second: RvalueRef<AnyPtr>,
) {
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
            let mut __bytes = (first).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        std_unique_ptr_int__std_default_delete_int__::constructor_2_3(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            AnyPtr::default(),
        );
    };
    return;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Ptr<Sq>>,), OrphanRuleMarker>
    for std_unique_ptr_Shape__std_default_delete_Shape__
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<Ptr<Sq>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_unique_ptr_Shape__std_default_delete_Shape__::constructor_3_1(
                __p.clone(),
                (args.read()).map_non_null(|__p| field_ptr!(__p, __base)),
            );
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<std_unique_ptr_int__std_default_delete_int__>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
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
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::copy_assign is never defined") } }
impl CopyAssignable for std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::copy_assign is never defined") } }
impl MoveAssignable for std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::move_assign is never defined") } }
impl CopyAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::move_assign is never defined") } }
impl MoveAssignable for std_optional_std_unique_ptr_int__std_default_delete_int___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Rect__std_default_delete_Rect__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Rect__std_default_delete_Rect__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = trivial__44.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_45.with(|_| ());
}
