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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Value<CxxVector<i32>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<CxxVector<i32>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Value<CxxVector<i32>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<CxxVector<i32>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_vector_int__std_allocator_int___ {}
impl std_less_std_vector_int__std_allocator_int___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<CxxVector<i32>>>,
        b: LvalueRef<Const<CxxVector<i32>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return LessThanComparable::is_less(
            ((a).clone()).bind_lvalue_const(),
            ((b).clone()).bind_lvalue_const(),
        );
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
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_0 ( allocator: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)> >>, args: LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)> >>, args: RvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ >,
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
pub fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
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
pub fn __cpp2rust_copied_6(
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
pub fn __cpp2rust_copied_7(
    __return: Ptr<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_8(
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
pub fn __cpp2rust_same_allocator_9(
    a: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_10(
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
pub fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_12(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_14(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_15(
    allocator: LvalueRef<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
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
pub struct std___cpp2rust_key_of_set_std_basic_string_char__ {}
impl std___cpp2rust_key_of_set_std_basic_string_char__ {
    pub fn key(value: LvalueRef<Const<Vec<i8>>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__ {
}
impl std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__ {
    pub fn key(
        value: LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    ) -> LvalueRef<Const<CxxVector<i32>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<Vec<i8>>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_basic_string_char__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<Vec<i8>>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<Vec<i8>> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_5 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_basic_string_char__>::null() , __allocator_ : Ptr::<CxxAllocator<Vec<i8>>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(88)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(56)]
    pub value: (Value<CxxVector<i32>>, Value<Vec<i8>>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
} }
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
pub fn __cpp2rust_tree_next_17(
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
pub fn __cpp2rust_tree_previous_18(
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
pub fn __cpp2rust_tree_replace_19(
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
pub fn __cpp2rust_tree_rotate_left_20(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_19((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_21(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_19((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_22(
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
                    __cpp2rust_tree_rotate_left_20((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_21((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_21((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_20((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_17 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_17 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Value<CxxVector<i32>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<CxxVector<i32>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Value<CxxVector<i32>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<CxxVector<i32>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (field!(this, __link_).cloned()).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_basic_string_char___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_previous_18(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_eq_23(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_25(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_26(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_vector_int__std_allocator_int___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<CxxVector<i32>>, Value<Vec<i8>>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_vector_int__std_allocator_int___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::insert_43_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_7 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_>, Value<bool>) > , value: LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ , value: LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_0: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_0,   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_0.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<CxxVector<i32> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__lower_bound_81_class_std_vector_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_25 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<CxxVector<i32> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<CxxVector<i32> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_18 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_22 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ =   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_3: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_3,   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_3.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<CxxVector<i32>>, Value<Vec<i8>>) > , mut last : Ptr< (Value<CxxVector<i32>>, Value<Vec<i8>>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_77_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<CxxVector<i32>>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_vector_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<CxxVector<i32> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub  fn constructor_4_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<Vec<i8>> >, last: ParameterObject<RandomAccessIterator<Vec<i8>> >, ) { let first = first.as_pointer(); let last = last.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
{ temporary!(__tmp_5: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_6: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_5, Constructor::construct( __tmp_5.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_6, Constructor::construct( __tmp_6.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_43_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_5.as_pointer()) , ParameterObject::bind(__tmp_6.as_pointer()) , ) }   } ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_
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
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_43_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_6 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , value: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_7: Value<(Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_7,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_7.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__count_84_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_8 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_26 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) }   ).const_cast() ) ;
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
left =   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_18 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_22 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); { return { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_9,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ref!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<Vec<i8>> > , last : ParameterObject<RandomAccessIterator<Vec<i8>> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.as_pointer(); 'loop_: while NotEqualComparable::is_not_equal(((first ).clone()).bind_lvalue_const(), ((last ).clone()).bind_lvalue_const()) { {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_40 ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) }   ;
} PrefixIncrement::prefix_increment(((first ).clone()).bind_lvalue()).as_pointer() ;
} } pub fn insert_43_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_40 ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} first . prefix_inc () ;
} } fn __new_77_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __upper_bound_82_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __count_84_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut last : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__upper_bound_82_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
'loop_: while  { (link ).clone() } != { (last ).clone() }  { 'for_body: { count . prefix_inc () ;
} link =   { __cpp2rust_tree_next_17 ( (link ).clone() , ) }   ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_vector_int___std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_vector_int__std_allocator_int___,
}
impl std_map_std_vector_int___std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ , }
impl std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<CxxVector<i32>>, Value<Vec<i8>>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ , }
impl std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_8_1(this: Ptr<Self>, __a0: ParameterObject<RandomAccessIterator<Vec<i8>> >, __a1: ParameterObject<RandomAccessIterator<Vec<i8>> >, ) { let __a0 = __a0.as_pointer(); let __a1 = __a1.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_4_1(field_ptr!(this, __base), ParameterObject::bind(__a0) , ParameterObject::bind(__a1) ) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<Vec<i8>> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m,  std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____  , |m| { temporary!(__tmp_11: Value<Box<[ (Value<CxxVector<i32>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_10: Value<CxxInitializerList<(Value<CxxVector<i32>>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_11 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( { let __v: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); CxxVector::construct( __v.as_pointer() , (((Rc::new(RefCell::new(CxxInitializerList::new( (Rc::new(RefCell::new(Box::<[_]>::from( [ 1 , 2 , ] ) ))).decay()  , 2) ))).as_pointer()).bind_parameter_object(),)) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes}  ))) , (Rc::new(RefCell::new( { let __v: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); CxxVector::construct( __v.as_pointer() , (((Rc::new(RefCell::new(CxxInitializerList::new( (Rc::new(RefCell::new(Box::<[_]>::from( [ 3 , ] ) ))).decay()  , 1) ))).as_pointer()).bind_parameter_object(),)) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes}  ))) , ] ) ))).decay()  , 2) )))) )  });
    object!(
        mut v,
        CxxVector<(Value<CxxVector<i32>>, Value<Vec<i8>>)>,
        |v| {
            CxxVector::construct_range( v , ((Rc::new(RefCell::new(  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object(), ())
        }
    );
    {
        match (
            match (
                {
                    let mut __tmp_14 = { ((v).size()) as u64 };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                    libcc2rs::cout()
                },
                { ((*(*(v).element(0_usize).upgrade().deref()).0.borrow()).size()) as u64 },
            ) {
                (__tmp_13, mut __tmp_15) => {
                    __tmp_13.with_mut(|__v: &mut Stream| __v.put(__tmp_15));
                    (__tmp_13).clone()
                }
            },
            { (*(*(v).element(1_usize).upgrade().deref()).1.borrow()).clone() },
        ) {
            (__tmp_12, mut __tmp_16) => {
                __tmp_12.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_16)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(a, CxxVector<i32>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let p: Value<(Value<CxxVector<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({ (*a.borrow()).clone() })),
        Rc::new(RefCell::new(2)),
    )));
    let _dtor_p = DestroyGuard::new(&p);
    object!(vv, CxxVector<CxxVector<i32>>, |vv| CxxVector::construct(
        vv.clone(),
        (2_usize, (a.as_pointer()).bind_lvalue_const())
    ));
    CxxVector::push_back(
        (vv.as_pointer()).bind_lvalue(),
        (a.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::emplace_back(
        (vv.as_pointer()).bind_lvalue(),
        (<LvalueRef<CxxVector<i32>>>::bind(a.as_pointer()),),
    );
    CxxVector::emplace_back(
        (vv.as_pointer()).bind_lvalue(),
        (<LvalueRef<CxxVector<i32>>>::bind({
            (*vv.borrow()).element(0_usize)
        }),),
    );
    object!(
        w,
        CxxVector<CxxVector<i32>>,
        |w| CxxVector::construct_range(
            w.clone(),
            (({ Rc::new(RefCell::new((*vv.borrow()).begin())) }).as_pointer())
                .bind_parameter_object(),
            (({ Rc::new(RefCell::new((*vv.borrow()).end())) }).as_pointer())
                .bind_parameter_object(),
            ()
        )
    );
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (w.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_17,
                Constructor::construct(
                    __tmp_17.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*w.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (({ Rc::new(RefCell::new((*vv.borrow()).begin())) }).as_pointer())
                .bind_parameter_object(),
            (({ Rc::new(RefCell::new((*vv.borrow()).end())) }).as_pointer())
                .bind_parameter_object(),
        )
    };
    CxxVector::assign_iterators(
        (w.as_pointer()).bind_lvalue(),
        (({ Rc::new(RefCell::new((*vv.borrow()).begin())) }).as_pointer()).bind_parameter_object(),
        (({ Rc::new(RefCell::new((*vv.borrow()).end())) }).as_pointer()).bind_parameter_object(),
    );
    {
        match (
            {
                let mut __tmp_19 = { ((*(*p.borrow()).0.borrow()).size()) as u64 };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_19));
                libcc2rs::cout()
            },
            { ((*w.borrow()).size()) as u64 },
        ) {
            (__tmp_18, mut __tmp_20) => {
                __tmp_18.with_mut(|__v: &mut Stream| __v.put(__tmp_20));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(x, CxxVector<Vec<i8>>, |x| CxxVector::construct(
        x.clone(),
        ()
    ));
    CxxVector::emplace_back(
        (x.as_pointer()).bind_lvalue(),
        (<LvalueRef<Vec<i8>>>::bind(s.as_pointer()),),
    );
    let cs: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"cs")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_cs = DestroyGuard::new(&cs);
    CxxVector::emplace_back(
        (x.as_pointer()).bind_lvalue(),
        (<RvalueRef<Const<Vec<i8>>>>::bind(cs.as_pointer()),),
    );
    CxxVector::emplace_back(
        (x.as_pointer()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(3))).as_pointer()),
            <RvalueRef<i8>>::bind((Rc::new(RefCell::new('q' as i8))).as_pointer()),
        ),
    );
    CxxVector::emplace_back(
        (x.as_pointer()).bind_lvalue(),
        (Ptr::<i8>::from_string_literal(b"lit"),),
    );
    CxxVector::emplace_back((x.as_pointer()).bind_lvalue(), ());
    object!(t,  std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___  , |t| { temporary!(__tmp_21: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_22: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_8_1(t.clone(), ParameterObject::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( *x.borrow()  ).begin() )))) , ParameterObject::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(( *x.borrow()  ).end() )))) )  });
    CxxVector::assign_iterators((x .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object()) ;
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators((x .as_pointer() ).bind_lvalue(), (temporary!(__tmp_23, Constructor::construct( __tmp_23.as_pointer() , ((({ Rc::new(RefCell::new(( *x.borrow()  ).begin() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) }   ))).as_pointer()).bind_parameter_object())
    };
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*x.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*x.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*e.upgrade().deref())))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(',' as i8));
                }
            };
        }
    }
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*cs.borrow()))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(mut z,  CxxVector<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___>  , |z| CxxVector::construct( z , ()) );
    CxxVector::emplace_back( &mut z  , (<LvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>::bind(t .as_pointer() ),)) ;
    CxxVector::emplace_back(
        &mut z,
        (
            <RvalueRef<RandomAccessIterator<Vec<i8>>>>::bind(
                ({ Rc::new(RefCell::new((*x.borrow()).begin())) }).as_pointer(),
            ),
            <RvalueRef<RandomAccessIterator<Vec<i8>>>>::bind(
                ({ Rc::new(RefCell::new((*x.borrow()).end())) }).as_pointer(),
            ),
        ),
    );
    {
        temporary!(__tmp_26: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_25: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back( &mut z  , (temporary!(__tmp_24, std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_11(__tmp_24.as_pointer(), ParameterObject::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_26 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"i" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 1) )))) ) )).bind_rvalue())
    };
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_28 = {
                        ({
                            std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::size ( LvalueRef::bind(field_ptr!((z ).element( 1_usize  ) , __base) ) , )
                        }) as u64
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_28));
                    libcc2rs::cout()
                },
                {
                    ({
                        let __object = field_ptr!((z).element(2_usize), __base);
                        temporary!(
                            __tmp_30 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"i")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_30.as_pointer() ) , )
                    }) as u64
                },
            ) {
                (__tmp_27, mut __tmp_29) => {
                    __tmp_27.with_mut(|__v: &mut Stream| __v.put(__tmp_29));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(
        mut y,
        CxxVector<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        |y| CxxVector::construct(y, ())
    );
    {
        temporary!(__tmp_31: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::emplace_back(
            &mut y,
            (
                Ptr::<i8>::from_string_literal(b"k"),
                <RvalueRef<CxxVector<i32>>>::bind(temporary!(
                    __tmp_31,
                    CxxVector::construct(
                        __tmp_31.as_pointer(),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
                            2
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),)
                    )
                )),
            ),
        )
    };
    {
        temporary!(__tmp_32: Value<(Value<Vec<i8>>, Value<CxxVector<i32>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut y,
            (temporary!(
                __tmp_32 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"l")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    })),
                    Rc::new(RefCell::new({
                        let __v: Value<CxxVector<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        CxxVector::construct(
                            __v.as_pointer(),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                (Rc::new(RefCell::new(Box::<[_]>::from([3])))).decay(),
                                1,
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }))
                )))
            ))
            .bind_rvalue(),
        )
    };
    CxxVector::emplace_back(
        &mut y,
        (
            <LvalueRef<Vec<i8>>>::bind(s.as_pointer()),
            <LvalueRef<CxxVector<i32>>>::bind(a.as_pointer()),
        ),
    );
    {
        let __begin1: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>> =
            Rc::new(RefCell::new((y).begin()));
        let __end1: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>> =
            Rc::new(RefCell::new((y).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_27: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let k: Ptr<Vec<i8>> = {
                (*__decomp_27.upgrade().deref())
                    .get_value::<0>()
                    .as_pointer()
            };
            let l: Ptr<CxxVector<i32>> = {
                (*__decomp_27.upgrade().deref())
                    .get_value::<1>()
                    .as_pointer()
            };
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*k.upgrade().deref())))
                    });
                    libcc2rs::cout()
                },
                { ((*l.upgrade().deref()).size()) as u64 },
            ) {
                (__tmp_33, mut __tmp_34) => {
                    __tmp_33.with_mut(|__v: &mut Stream| __v.put(__tmp_34));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    0
}
pub fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_29(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_30(
    self_: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_31(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<CxxVector<i32>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_32(
    self_: LvalueRef<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<CxxVector<i32>>, Value<Vec<i8>>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}pub fn allocator_allocate_33 ( self_: LvalueRef<CxxAllocator<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> >, mut n : usize , mut _a2 : AnyPtr , ) -> Ptr< std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >{
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_max_size_34(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_35(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_36(
    _a0: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(56usize as u64)
        as usize;
}
pub fn allocator_max_size_37(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_38(
    _a0: LvalueRef<Const<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(56usize as u64)
        as usize;
}
pub fn allocator_max_size_39(
    _a0: LvalueRef<Const<CxxAllocator<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> >>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_construct_40(
    _a0: LvalueRef<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<CxxVector<i32>>, Value<Vec<i8>>)>,
    args: LvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<CxxVector<i32>>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_41(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
    args: LvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_42(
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
pub fn allocator_construct_43(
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
pub fn allocator_construct_44(
    _a0: LvalueRef<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<CxxVector<i32>>, Value<Vec<i8>>)>,
    args: RvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<CxxVector<i32>>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_45(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
    args: LvalueRef<Const<CxxVector<i32>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_46(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_47(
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
pub fn allocator_construct_48(
    _a0: LvalueRef<CxxAllocator<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> >,
    mut object : Ptr< std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >,
    args: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >();
        std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_4(__p.clone(), RvalueRef::bind((args ).clone() )) ;
        __p
    };
}
pub fn allocator_construct_49(
    _a0: LvalueRef<CxxAllocator<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> >,
    mut object : Ptr< std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >,
    args: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >();
        std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_3(__p.clone(), LvalueRef::bind((args ).clone() )) ;
        __p
    };
}
pub fn allocator_construct_50(
    _a0: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
    mut object: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
    args: RvalueRef<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<CxxVector<i32>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_51(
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
pub fn allocator_destroy_52(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_53(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_54(
    _a0: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
    mut object: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_55(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_56(
    _a0: LvalueRef<CxxAllocator<(Value<CxxVector<i32>>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<CxxVector<i32>>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_57(
    _a0: LvalueRef<CxxAllocator<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> >,
    mut object : Ptr< std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_operator_EqualEqual_58(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<i32>>,
        (LvalueRef<CxxVector<i32>>,),
        OrphanRuleMarker,
    > for CxxVector<i32>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<i32>>>,
        p: Ptr<CxxVector<i32>>,
        __args: (LvalueRef<CxxVector<i32>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<i32>>();
            CxxVector::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (LvalueRef<Vec<i8>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (LvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (RvalueRef<Const<Vec<i8>>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Const<Vec<i8>>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<i8>>,
        (RvalueRef<i32>, RvalueRef<i8>),
        OrphanRuleMarker,
    > for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<i32>, RvalueRef<i8>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(
                vec![args_3.read(); ((args_2.read()) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (Ptr<i8>,), OrphanRuleMarker> for Vec<i8> {
    fn emplace_construct(a: LvalueRef<CxxAllocator<Vec<i8>>>, p: Ptr<Vec<i8>>, __args: (Ptr<i8>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (), OrphanRuleMarker> for Vec<i8> {
    fn emplace_construct(a: LvalueRef<CxxAllocator<Vec<i8>>>, p: Ptr<Vec<i8>>, __args: ()) {
        let () = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(vec![0]);
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self> , (LvalueRef<Self >,), OrphanRuleMarker> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { fn emplace_construct ( a: LvalueRef<CxxAllocator<Self> >, p: Ptr< Self > , __args: (LvalueRef<Self >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); & ( { let __p = ((p ).to_any() ).reinterpret_cast::<Self >(); std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_3(__p.clone(), LvalueRef::bind((args ).clone() )) ;
__p } ) ;
} }
impl Cpp17EmplaceConstructible<CxxAllocator<Self> , (RvalueRef<RandomAccessIterator<Vec<i8>> >,RvalueRef<RandomAccessIterator<Vec<i8>> >,), OrphanRuleMarker> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { fn emplace_construct ( a: LvalueRef<CxxAllocator<Self> >, p: Ptr< Self > , __args: (RvalueRef<RandomAccessIterator<Vec<i8>> >,RvalueRef<RandomAccessIterator<Vec<i8>> >,) ) { let (args_2,args_3,) = __args; let a = a.as_pointer(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); { temporary!(__tmp_35: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));& ( { let __p = ((p ).to_any() ).reinterpret_cast::<Self >(); std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_8_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_35, Constructor::construct( __tmp_35.as_pointer() , (((args_2 ).clone()).bind_rvalue(),)) )) , ParameterObject::bind(temporary!(__tmp_36, Constructor::construct( __tmp_36.as_pointer() , (((args_3 ).clone()).bind_rvalue(),)) )) ) ;
__p } ) ;
} } }
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        (Ptr<i8>, RvalueRef<CxxVector<i32>>),
        OrphanRuleMarker,
    > for (Value<Vec<i8>>, Value<CxxVector<i32>>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
        p: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        __args: (Ptr<i8>, RvalueRef<CxxVector<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<CxxVector<i32>>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new({
                    let mut __bytes = (args_2).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                })),
                Rc::new(RefCell::new({
                    let __v: Value<CxxVector<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    CxxVector::construct(__v.as_pointer(), (((args_3).clone()).bind_rvalue(),));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        (LvalueRef<Vec<i8>>, LvalueRef<CxxVector<i32>>),
        OrphanRuleMarker,
    > for (Value<Vec<i8>>, Value<CxxVector<i32>>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
        p: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        __args: (LvalueRef<Vec<i8>>, LvalueRef<CxxVector<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<CxxVector<i32>>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new({ (*args_2.upgrade().deref()).clone() })),
                Rc::new(RefCell::new({ (*args_3.upgrade().deref()).clone() })),
            ));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<CxxVector<i32>>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type IndirectionResult = LvalueRef<Const<Vec<i8>>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_eq_23 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_ne_25 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_24(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_ne_26(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
pub fn __cpp2rust_init_globals() {}
