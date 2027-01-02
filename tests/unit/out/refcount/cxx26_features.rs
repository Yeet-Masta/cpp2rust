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
#[is_three_way_comparable]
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn end_0(arr_: Ptr<std_text_encoding__Rep>) -> Ptr<std_text_encoding__Rep> {
    return arr_.offset((897_u64) as isize);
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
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
pub fn __cpp2rust_copied_4(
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
pub fn __cpp2rust_same_allocator_5(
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
pub fn __cpp2rust_takes_memory_6(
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
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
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
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt({
            StrongOrdering::from(
                (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = field!(this , __node_).cloned() ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
} }
pub fn __cpp2rust_tree_next_10(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return (link).clone();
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
pub fn __cpp2rust_tree_previous_11(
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
        return (link).clone();
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return (parent).clone();
}
pub fn __cpp2rust_tree_replace_12(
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
pub fn __cpp2rust_tree_rotate_left_13(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_12((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_14(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_12((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_15(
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
                    __cpp2rust_tree_rotate_left_13((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_14((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_14((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_13((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_10 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_10 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_79_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_0: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_0,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_0.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_85_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_16 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_79_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return (parent ).clone() ;
} previous =   { __cpp2rust_tree_previous_11 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_15 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_3: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_3,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_3.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_79_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return (top ).clone() ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<i32>) > , mut last : Ptr< (Value<Vec<i8>>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_79_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_79_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return (bound ).clone() ;
} fn __find_85_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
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
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec(t_.decay()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec((t_.decay()).to_last()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
impl std_ranges___access__Size {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
impl std_ranges___access__Data {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return t_.decay();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_17: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_18: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_19: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_20: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
thread_local!(
    pub static data_21: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_text_encoding_aliases_view_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CBegin {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CEnd {}
thread_local!(
    pub static cbegin_22: Value<std_ranges___access__CBegin> =
        Rc::new(RefCell::new(<std_ranges___access__CBegin>::default()));
);
thread_local!(
    pub static cend_23: Value<std_ranges___access__CEnd> =
        Rc::new(RefCell::new(<std_ranges___access__CEnd>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_24: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_25: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
    }
}
thread_local!(
    pub static npos_26: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn copy(
        this: LvalueRef<Const<Self>>,
        mut to: Ptr<i8>,
        mut n: usize,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        let mut from: std_basic_string_view_char__std_char_traits_char__ = {
            std_basic_string_view_char__std_char_traits_char__::substr(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        {
            char_traits_copy_27((to).clone(), (from.data_).clone(), from.size_)
        };
        return from.size_;
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((pos) as isize),
                if n < (field!(this, size_).read()).wrapping_sub(pos) {
                    n
                } else {
                    (field!(this, size_).read()).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_31(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_28(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_28(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    pub fn find_47(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while pos < field!(this, size_).read() {
            'for_body: {
                if {
                    char_traits_eq_29(
                        LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                } {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_5: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_5 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_29(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_5.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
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
        std_basic_string_view_char__std_char_traits_char__::compare_31(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_eq_31(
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
        std_basic_string_view_char__std_char_traits_char__::compare_31(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn first_32(mut ts_0: i32, mut ts_1: f64, mut ts_2: i8) -> i32 {
    return ts_0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct triple {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
    #[offset(8)]
    pub c: i32,
}
pub fn sum_all_33(mut t: triple) -> i32 {
    let __decomp_34: Value<triple> = Rc::new(RefCell::new(t));
    return { (*__decomp_34.borrow()).a }
        + ({ (*__decomp_34.borrow()).b } + { (*__decomp_34.borrow()).c });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn cube_35(mut n: i32) -> i32 {
    return (n * n) * n;
}
pub fn checked_36(mut n: i32) -> i32 {
    const _: () = assert!(::std::mem::size_of::<i32>() == 4_usize, "sizeof(n) == 4");;
    return n;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct any_kind {}
impl any_kind {
    pub fn operator_index_1_int_int_int(
        this: LvalueRef<Const<Self>>,
        mut a_0: i32,
        mut a_1: i32,
        mut a_2: i32,
    ) -> i32 {
        let this = this.const_cast();
        return a_0 * (a_1 * (a_2 * 1));
    }
}
pub type color = i32;
pub const color_red: color = 0;
pub const color_green: color = 1;
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d %g\n", { first_32(3, 2.5_f64, 'x' as i8,) }, 1.5_f64);
    printf!(b"%d\n", { sum_all_33(triple { a: 1, b: 2, c: 3 },) });
    let __decomp_37: Value<point> = Rc::new(RefCell::new(point { x: 4, y: 5 }));
    let __decomp_38: Value<point> = Rc::new(RefCell::new(point { x: 6, y: 7 }));
    printf!(b"%d %d\n", { (*__decomp_37.borrow()).x }, {
        (*__decomp_38.borrow()).y
    });
    {
        let __decomp_39: Value<(Value<bool>, Value<i32>)> = Rc::new(RefCell::new((
            Rc::new(RefCell::new(true)),
            Rc::new(RefCell::new(9)),
        )));
        let ok: Ptr<bool> = { (*__decomp_39.borrow()).get_value::<0>().as_pointer() };
        let value: Ptr<i32> = { (*__decomp_39.borrow()).get_value::<1>().as_pointer() };
        if ok.read() {
            printf!(b"%d\n", value.read());
        }
    }
    printf!(b"%d %d\n", { cube_35(3,) }, { checked_36(8,) });
    {
        temporary!(__tmp_6: Value<any_kind > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            any_kind::operator_index_1_int_int_int(
                LvalueRef::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new(<any_kind>::default()))
                )),
                2,
                3,
                4,
            )
        })
    };
    let __decomp_40: Value<point> = Rc::new(RefCell::new(point { x: 10, y: 20 }));
    printf!(b"%d %d\n", { (*__decomp_40.borrow()).x }, {
        (*__decomp_40.borrow()).y
    });
    printf!(
        b"%zu %c\n",
        ::std::mem::size_of::<[u8; 4]>(),
        ({
            let __idx0 = (0) as usize;
            data_41.with(|rc| rc.borrow()[__idx0])
        }) as i32
    );
    {
        let mut i: i32 = 0;
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<Vec<i8>> = temporary!(
            __tmp_7 = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        );
        let __begin1: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(__range1.decay())));
        let __end1: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((__range1.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read();
            printf!(b"%d%c ", i.postfix_inc(), c as i32);
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    object!(m,  std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  , |m| { temporary!(__tmp_9: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_8: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_9 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( 1  ))) , ] ) ))).decay()  , 1) )))) )  });
    {
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new({ temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_10 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_56 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_10.as_pointer() ) , ) }   } )) ;
        if {
            temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_11 = Rc::new(RefCell::new({
                        std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                    }))
                );
                operator_eq_16(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            })
        } {
            printf!(b"%s\n", {
                (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).0 .decay()
            });
        }
    }
    0
}
thread_local!(
    static data_41: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::from([
        47 as u8, 47 as u8, 32 as u8, 67 as u8,
    ])));
);
pub fn __cpp2rust_next_of_encoding_42(
    name: std_basic_string_view_char__std_char_traits_char__,
    pos: LvalueRef<usize>,
    after_digit: LvalueRef<bool>,
) -> i8 {
    let pos = pos.as_pointer();
    let after_digit = after_digit.as_pointer();
    let name: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(name));
    'loop_: while { pos.read() } < {
        {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                name.as_pointer(),
            ))
        }
    } {
        let mut c: i8 = ({
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(name.as_pointer()),
                pos.with_mut(|__v| __v.postfix_inc()),
            )
        })
        .const_cast()
        .read();
        if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
            c = (((c as i32) - (('A' as i8) as i32)) + (('a' as i8) as i32)) as i8;
        }
        let mut digit: bool =
            ((c as i32) >= (('0' as i8) as i32)) && ((c as i32) <= (('9' as i8) as i32));
        if (!(digit))
            && (!(((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32))))
        {
            after_digit.write(false);
            continue 'loop_;
        }
        if ((c as i32) == (('0' as i8) as i32)) && (!(after_digit.read())) {
            continue 'loop_;
        }
        after_digit.write(digit);
        return c;
    }
    return 0_i8;
}
pub fn __cpp2rust_same_encoding_43(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let i: Value<usize> = Rc::new(RefCell::new(0_usize));
    let j: Value<usize> = Rc::new(RefCell::new(0_usize));
    let digit_a: Value<bool> = Rc::new(RefCell::new(false));
    let digit_b: Value<bool> = Rc::new(RefCell::new(false));
    'loop_: while true {
        let mut c: i8 = {
            __cpp2rust_next_of_encoding_42(
                (a).clone(),
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(digit_a.as_pointer()),
            )
        };
        if (c as i32)
            != (({
                __cpp2rust_next_of_encoding_42(
                    (b).clone(),
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(digit_b.as_pointer()),
                )
            }) as i32)
        {
            return false;
        }
        if (c as i32) == 0 {
            return true;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_environment_encoding_44() -> std_basic_string_view_char__std_char_traits_char__ {
    let mut name: std_basic_string_view_char__std_char_traits_char__ =
        <std_basic_string_view_char__std_char_traits_char__>::default();
    {
        let mut locale: Ptr<CLocale> = libcc2rs::c_newlocale(
            1 << 0,
            Ptr::<i8>::from_string_literal(b""),
            Ptr::<CLocale>::null(),
        );
        if !(locale).is_null() {
            name = {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    { nl_langinfo_l_foreign((14_u32) as i32, (locale).clone()) },
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            libcc2rs::c_freelocale((locale).clone());
        }
    }
    return name;
}
thread_local!(
    pub static max_name_length_45: Value<usize> = Rc::new(RefCell::new(63_usize));
);
pub type std_text_encoding_id = i32;
pub const std_text_encoding_id_other: std_text_encoding_id = 1;
pub const std_text_encoding_id_unknown: std_text_encoding_id = 2;
pub const std_text_encoding_id_ASCII: std_text_encoding_id = 3;
pub const std_text_encoding_id_ISOLatin1: std_text_encoding_id = 4;
pub const std_text_encoding_id_ISOLatin2: std_text_encoding_id = 5;
pub const std_text_encoding_id_ISOLatin3: std_text_encoding_id = 6;
pub const std_text_encoding_id_ISOLatin4: std_text_encoding_id = 7;
pub const std_text_encoding_id_ISOLatinCyrillic: std_text_encoding_id = 8;
pub const std_text_encoding_id_ISOLatinArabic: std_text_encoding_id = 9;
pub const std_text_encoding_id_ISOLatinGreek: std_text_encoding_id = 10;
pub const std_text_encoding_id_ISOLatinHebrew: std_text_encoding_id = 11;
pub const std_text_encoding_id_ISOLatin5: std_text_encoding_id = 12;
pub const std_text_encoding_id_ISOLatin6: std_text_encoding_id = 13;
pub const std_text_encoding_id_ISOTextComm: std_text_encoding_id = 14;
pub const std_text_encoding_id_HalfWidthKatakana: std_text_encoding_id = 15;
pub const std_text_encoding_id_JISEncoding: std_text_encoding_id = 16;
pub const std_text_encoding_id_ShiftJIS: std_text_encoding_id = 17;
pub const std_text_encoding_id_EUCPkdFmtJapanese: std_text_encoding_id = 18;
pub const std_text_encoding_id_EUCFixWidJapanese: std_text_encoding_id = 19;
pub const std_text_encoding_id_ISO4UnitedKingdom: std_text_encoding_id = 20;
pub const std_text_encoding_id_ISO11SwedishForNames: std_text_encoding_id = 21;
pub const std_text_encoding_id_ISO15Italian: std_text_encoding_id = 22;
pub const std_text_encoding_id_ISO17Spanish: std_text_encoding_id = 23;
pub const std_text_encoding_id_ISO21German: std_text_encoding_id = 24;
pub const std_text_encoding_id_ISO60DanishNorwegian: std_text_encoding_id = 25;
pub const std_text_encoding_id_ISO69French: std_text_encoding_id = 26;
pub const std_text_encoding_id_ISO10646UTF1: std_text_encoding_id = 27;
pub const std_text_encoding_id_ISO646basic1983: std_text_encoding_id = 28;
pub const std_text_encoding_id_INVARIANT: std_text_encoding_id = 29;
pub const std_text_encoding_id_ISO2IntlRefVersion: std_text_encoding_id = 30;
pub const std_text_encoding_id_NATSSEFI: std_text_encoding_id = 31;
pub const std_text_encoding_id_NATSSEFIADD: std_text_encoding_id = 32;
pub const std_text_encoding_id_ISO10Swedish: std_text_encoding_id = 35;
pub const std_text_encoding_id_KSC56011987: std_text_encoding_id = 36;
pub const std_text_encoding_id_ISO2022KR: std_text_encoding_id = 37;
pub const std_text_encoding_id_EUCKR: std_text_encoding_id = 38;
pub const std_text_encoding_id_ISO2022JP: std_text_encoding_id = 39;
pub const std_text_encoding_id_ISO2022JP2: std_text_encoding_id = 40;
pub const std_text_encoding_id_ISO13JISC6220jp: std_text_encoding_id = 41;
pub const std_text_encoding_id_ISO14JISC6220ro: std_text_encoding_id = 42;
pub const std_text_encoding_id_ISO16Portuguese: std_text_encoding_id = 43;
pub const std_text_encoding_id_ISO18Greek7Old: std_text_encoding_id = 44;
pub const std_text_encoding_id_ISO19LatinGreek: std_text_encoding_id = 45;
pub const std_text_encoding_id_ISO25French: std_text_encoding_id = 46;
pub const std_text_encoding_id_ISO27LatinGreek1: std_text_encoding_id = 47;
pub const std_text_encoding_id_ISO5427Cyrillic: std_text_encoding_id = 48;
pub const std_text_encoding_id_ISO42JISC62261978: std_text_encoding_id = 49;
pub const std_text_encoding_id_ISO47BSViewdata: std_text_encoding_id = 50;
pub const std_text_encoding_id_ISO49INIS: std_text_encoding_id = 51;
pub const std_text_encoding_id_ISO50INIS8: std_text_encoding_id = 52;
pub const std_text_encoding_id_ISO51INISCyrillic: std_text_encoding_id = 53;
pub const std_text_encoding_id_ISO54271981: std_text_encoding_id = 54;
pub const std_text_encoding_id_ISO5428Greek: std_text_encoding_id = 55;
pub const std_text_encoding_id_ISO57GB1988: std_text_encoding_id = 56;
pub const std_text_encoding_id_ISO58GB231280: std_text_encoding_id = 57;
pub const std_text_encoding_id_ISO61Norwegian2: std_text_encoding_id = 58;
pub const std_text_encoding_id_ISO70VideotexSupp1: std_text_encoding_id = 59;
pub const std_text_encoding_id_ISO84Portuguese2: std_text_encoding_id = 60;
pub const std_text_encoding_id_ISO85Spanish2: std_text_encoding_id = 61;
pub const std_text_encoding_id_ISO86Hungarian: std_text_encoding_id = 62;
pub const std_text_encoding_id_ISO87JISX0208: std_text_encoding_id = 63;
pub const std_text_encoding_id_ISO88Greek7: std_text_encoding_id = 64;
pub const std_text_encoding_id_ISO89ASMO449: std_text_encoding_id = 65;
pub const std_text_encoding_id_ISO90: std_text_encoding_id = 66;
pub const std_text_encoding_id_ISO91JISC62291984a: std_text_encoding_id = 67;
pub const std_text_encoding_id_ISO92JISC62991984b: std_text_encoding_id = 68;
pub const std_text_encoding_id_ISO93JIS62291984badd: std_text_encoding_id = 69;
pub const std_text_encoding_id_ISO94JIS62291984hand: std_text_encoding_id = 70;
pub const std_text_encoding_id_ISO95JIS62291984handadd: std_text_encoding_id = 71;
pub const std_text_encoding_id_ISO96JISC62291984kana: std_text_encoding_id = 72;
pub const std_text_encoding_id_ISO2033: std_text_encoding_id = 73;
pub const std_text_encoding_id_ISO99NAPLPS: std_text_encoding_id = 74;
pub const std_text_encoding_id_ISO102T617bit: std_text_encoding_id = 75;
pub const std_text_encoding_id_ISO103T618bit: std_text_encoding_id = 76;
pub const std_text_encoding_id_ISO111ECMACyrillic: std_text_encoding_id = 77;
pub const std_text_encoding_id_ISO121Canadian1: std_text_encoding_id = 78;
pub const std_text_encoding_id_ISO122Canadian2: std_text_encoding_id = 79;
pub const std_text_encoding_id_ISO123CSAZ24341985gr: std_text_encoding_id = 80;
pub const std_text_encoding_id_ISO88596E: std_text_encoding_id = 81;
pub const std_text_encoding_id_ISO88596I: std_text_encoding_id = 82;
pub const std_text_encoding_id_ISO128T101G2: std_text_encoding_id = 83;
pub const std_text_encoding_id_ISO88598E: std_text_encoding_id = 84;
pub const std_text_encoding_id_ISO88598I: std_text_encoding_id = 85;
pub const std_text_encoding_id_ISO139CSN369103: std_text_encoding_id = 86;
pub const std_text_encoding_id_ISO141JUSIB1002: std_text_encoding_id = 87;
pub const std_text_encoding_id_ISO143IECP271: std_text_encoding_id = 88;
pub const std_text_encoding_id_ISO146Serbian: std_text_encoding_id = 89;
pub const std_text_encoding_id_ISO147Macedonian: std_text_encoding_id = 90;
pub const std_text_encoding_id_ISO150: std_text_encoding_id = 91;
pub const std_text_encoding_id_ISO151Cuba: std_text_encoding_id = 92;
pub const std_text_encoding_id_ISO6937Add: std_text_encoding_id = 93;
pub const std_text_encoding_id_ISO153GOST1976874: std_text_encoding_id = 94;
pub const std_text_encoding_id_ISO8859Supp: std_text_encoding_id = 95;
pub const std_text_encoding_id_ISO10367Box: std_text_encoding_id = 96;
pub const std_text_encoding_id_ISO158Lap: std_text_encoding_id = 97;
pub const std_text_encoding_id_ISO159JISX02121990: std_text_encoding_id = 98;
pub const std_text_encoding_id_ISO646Danish: std_text_encoding_id = 99;
pub const std_text_encoding_id_USDK: std_text_encoding_id = 100;
pub const std_text_encoding_id_DKUS: std_text_encoding_id = 101;
pub const std_text_encoding_id_KSC5636: std_text_encoding_id = 102;
pub const std_text_encoding_id_Unicode11UTF7: std_text_encoding_id = 103;
pub const std_text_encoding_id_ISO2022CN: std_text_encoding_id = 104;
pub const std_text_encoding_id_ISO2022CNEXT: std_text_encoding_id = 105;
pub const std_text_encoding_id_UTF8: std_text_encoding_id = 106;
pub const std_text_encoding_id_ISO885913: std_text_encoding_id = 109;
pub const std_text_encoding_id_ISO885914: std_text_encoding_id = 110;
pub const std_text_encoding_id_ISO885915: std_text_encoding_id = 111;
pub const std_text_encoding_id_ISO885916: std_text_encoding_id = 112;
pub const std_text_encoding_id_GBK: std_text_encoding_id = 113;
pub const std_text_encoding_id_GB18030: std_text_encoding_id = 114;
pub const std_text_encoding_id_OSDEBCDICDF0415: std_text_encoding_id = 115;
pub const std_text_encoding_id_OSDEBCDICDF03IRV: std_text_encoding_id = 116;
pub const std_text_encoding_id_OSDEBCDICDF041: std_text_encoding_id = 117;
pub const std_text_encoding_id_ISO115481: std_text_encoding_id = 118;
pub const std_text_encoding_id_KZ1048: std_text_encoding_id = 119;
pub const std_text_encoding_id_UCS2: std_text_encoding_id = 1000;
pub const std_text_encoding_id_UCS4: std_text_encoding_id = 1001;
pub const std_text_encoding_id_UnicodeASCII: std_text_encoding_id = 1002;
pub const std_text_encoding_id_UnicodeLatin1: std_text_encoding_id = 1003;
pub const std_text_encoding_id_UnicodeJapanese: std_text_encoding_id = 1004;
pub const std_text_encoding_id_UnicodeIBM1261: std_text_encoding_id = 1005;
pub const std_text_encoding_id_UnicodeIBM1268: std_text_encoding_id = 1006;
pub const std_text_encoding_id_UnicodeIBM1276: std_text_encoding_id = 1007;
pub const std_text_encoding_id_UnicodeIBM1264: std_text_encoding_id = 1008;
pub const std_text_encoding_id_UnicodeIBM1265: std_text_encoding_id = 1009;
pub const std_text_encoding_id_Unicode11: std_text_encoding_id = 1010;
pub const std_text_encoding_id_SCSU: std_text_encoding_id = 1011;
pub const std_text_encoding_id_UTF7: std_text_encoding_id = 1012;
pub const std_text_encoding_id_UTF16BE: std_text_encoding_id = 1013;
pub const std_text_encoding_id_UTF16LE: std_text_encoding_id = 1014;
pub const std_text_encoding_id_UTF16: std_text_encoding_id = 1015;
pub const std_text_encoding_id_CESU8: std_text_encoding_id = 1016;
pub const std_text_encoding_id_UTF32: std_text_encoding_id = 1017;
pub const std_text_encoding_id_UTF32BE: std_text_encoding_id = 1018;
pub const std_text_encoding_id_UTF32LE: std_text_encoding_id = 1019;
pub const std_text_encoding_id_BOCU1: std_text_encoding_id = 1020;
pub const std_text_encoding_id_UTF7IMAP: std_text_encoding_id = 1021;
pub const std_text_encoding_id_Windows30Latin1: std_text_encoding_id = 2000;
pub const std_text_encoding_id_Windows31Latin1: std_text_encoding_id = 2001;
pub const std_text_encoding_id_Windows31Latin2: std_text_encoding_id = 2002;
pub const std_text_encoding_id_Windows31Latin5: std_text_encoding_id = 2003;
pub const std_text_encoding_id_HPRoman8: std_text_encoding_id = 2004;
pub const std_text_encoding_id_AdobeStandardEncoding: std_text_encoding_id = 2005;
pub const std_text_encoding_id_VenturaUS: std_text_encoding_id = 2006;
pub const std_text_encoding_id_VenturaInternational: std_text_encoding_id = 2007;
pub const std_text_encoding_id_DECMCS: std_text_encoding_id = 2008;
pub const std_text_encoding_id_PC850Multilingual: std_text_encoding_id = 2009;
pub const std_text_encoding_id_PC8DanishNorwegian: std_text_encoding_id = 2012;
pub const std_text_encoding_id_PC862LatinHebrew: std_text_encoding_id = 2013;
pub const std_text_encoding_id_PC8Turkish: std_text_encoding_id = 2014;
pub const std_text_encoding_id_IBMSymbols: std_text_encoding_id = 2015;
pub const std_text_encoding_id_IBMThai: std_text_encoding_id = 2016;
pub const std_text_encoding_id_HPLegal: std_text_encoding_id = 2017;
pub const std_text_encoding_id_HPPiFont: std_text_encoding_id = 2018;
pub const std_text_encoding_id_HPMath8: std_text_encoding_id = 2019;
pub const std_text_encoding_id_HPPSMath: std_text_encoding_id = 2020;
pub const std_text_encoding_id_HPDesktop: std_text_encoding_id = 2021;
pub const std_text_encoding_id_VenturaMath: std_text_encoding_id = 2022;
pub const std_text_encoding_id_MicrosoftPublishing: std_text_encoding_id = 2023;
pub const std_text_encoding_id_Windows31J: std_text_encoding_id = 2024;
pub const std_text_encoding_id_GB2312: std_text_encoding_id = 2025;
pub const std_text_encoding_id_Big5: std_text_encoding_id = 2026;
pub const std_text_encoding_id_Macintosh: std_text_encoding_id = 2027;
pub const std_text_encoding_id_IBM037: std_text_encoding_id = 2028;
pub const std_text_encoding_id_IBM038: std_text_encoding_id = 2029;
pub const std_text_encoding_id_IBM273: std_text_encoding_id = 2030;
pub const std_text_encoding_id_IBM274: std_text_encoding_id = 2031;
pub const std_text_encoding_id_IBM275: std_text_encoding_id = 2032;
pub const std_text_encoding_id_IBM277: std_text_encoding_id = 2033;
pub const std_text_encoding_id_IBM278: std_text_encoding_id = 2034;
pub const std_text_encoding_id_IBM280: std_text_encoding_id = 2035;
pub const std_text_encoding_id_IBM281: std_text_encoding_id = 2036;
pub const std_text_encoding_id_IBM284: std_text_encoding_id = 2037;
pub const std_text_encoding_id_IBM285: std_text_encoding_id = 2038;
pub const std_text_encoding_id_IBM290: std_text_encoding_id = 2039;
pub const std_text_encoding_id_IBM297: std_text_encoding_id = 2040;
pub const std_text_encoding_id_IBM420: std_text_encoding_id = 2041;
pub const std_text_encoding_id_IBM423: std_text_encoding_id = 2042;
pub const std_text_encoding_id_IBM424: std_text_encoding_id = 2043;
pub const std_text_encoding_id_PC8CodePage437: std_text_encoding_id = 2011;
pub const std_text_encoding_id_IBM500: std_text_encoding_id = 2044;
pub const std_text_encoding_id_IBM851: std_text_encoding_id = 2045;
pub const std_text_encoding_id_PCp852: std_text_encoding_id = 2010;
pub const std_text_encoding_id_IBM855: std_text_encoding_id = 2046;
pub const std_text_encoding_id_IBM857: std_text_encoding_id = 2047;
pub const std_text_encoding_id_IBM860: std_text_encoding_id = 2048;
pub const std_text_encoding_id_IBM861: std_text_encoding_id = 2049;
pub const std_text_encoding_id_IBM863: std_text_encoding_id = 2050;
pub const std_text_encoding_id_IBM864: std_text_encoding_id = 2051;
pub const std_text_encoding_id_IBM865: std_text_encoding_id = 2052;
pub const std_text_encoding_id_IBM868: std_text_encoding_id = 2053;
pub const std_text_encoding_id_IBM869: std_text_encoding_id = 2054;
pub const std_text_encoding_id_IBM870: std_text_encoding_id = 2055;
pub const std_text_encoding_id_IBM871: std_text_encoding_id = 2056;
pub const std_text_encoding_id_IBM880: std_text_encoding_id = 2057;
pub const std_text_encoding_id_IBM891: std_text_encoding_id = 2058;
pub const std_text_encoding_id_IBM903: std_text_encoding_id = 2059;
pub const std_text_encoding_id_IBM904: std_text_encoding_id = 2060;
pub const std_text_encoding_id_IBM905: std_text_encoding_id = 2061;
pub const std_text_encoding_id_IBM918: std_text_encoding_id = 2062;
pub const std_text_encoding_id_IBM1026: std_text_encoding_id = 2063;
pub const std_text_encoding_id_IBMEBCDICATDE: std_text_encoding_id = 2064;
pub const std_text_encoding_id_EBCDICATDEA: std_text_encoding_id = 2065;
pub const std_text_encoding_id_EBCDICCAFR: std_text_encoding_id = 2066;
pub const std_text_encoding_id_EBCDICDKNO: std_text_encoding_id = 2067;
pub const std_text_encoding_id_EBCDICDKNOA: std_text_encoding_id = 2068;
pub const std_text_encoding_id_EBCDICFISE: std_text_encoding_id = 2069;
pub const std_text_encoding_id_EBCDICFISEA: std_text_encoding_id = 2070;
pub const std_text_encoding_id_EBCDICFR: std_text_encoding_id = 2071;
pub const std_text_encoding_id_EBCDICIT: std_text_encoding_id = 2072;
pub const std_text_encoding_id_EBCDICPT: std_text_encoding_id = 2073;
pub const std_text_encoding_id_EBCDICES: std_text_encoding_id = 2074;
pub const std_text_encoding_id_EBCDICESA: std_text_encoding_id = 2075;
pub const std_text_encoding_id_EBCDICESS: std_text_encoding_id = 2076;
pub const std_text_encoding_id_EBCDICUK: std_text_encoding_id = 2077;
pub const std_text_encoding_id_EBCDICUS: std_text_encoding_id = 2078;
pub const std_text_encoding_id_Unknown8BiT: std_text_encoding_id = 2079;
pub const std_text_encoding_id_Mnemonic: std_text_encoding_id = 2080;
pub const std_text_encoding_id_Mnem: std_text_encoding_id = 2081;
pub const std_text_encoding_id_VISCII: std_text_encoding_id = 2082;
pub const std_text_encoding_id_VIQR: std_text_encoding_id = 2083;
pub const std_text_encoding_id_KOI8R: std_text_encoding_id = 2084;
pub const std_text_encoding_id_HZGB2312: std_text_encoding_id = 2085;
pub const std_text_encoding_id_IBM866: std_text_encoding_id = 2086;
pub const std_text_encoding_id_PC775Baltic: std_text_encoding_id = 2087;
pub const std_text_encoding_id_KOI8U: std_text_encoding_id = 2088;
pub const std_text_encoding_id_IBM00858: std_text_encoding_id = 2089;
pub const std_text_encoding_id_IBM00924: std_text_encoding_id = 2090;
pub const std_text_encoding_id_IBM01140: std_text_encoding_id = 2091;
pub const std_text_encoding_id_IBM01141: std_text_encoding_id = 2092;
pub const std_text_encoding_id_IBM01142: std_text_encoding_id = 2093;
pub const std_text_encoding_id_IBM01143: std_text_encoding_id = 2094;
pub const std_text_encoding_id_IBM01144: std_text_encoding_id = 2095;
pub const std_text_encoding_id_IBM01145: std_text_encoding_id = 2096;
pub const std_text_encoding_id_IBM01146: std_text_encoding_id = 2097;
pub const std_text_encoding_id_IBM01147: std_text_encoding_id = 2098;
pub const std_text_encoding_id_IBM01148: std_text_encoding_id = 2099;
pub const std_text_encoding_id_IBM01149: std_text_encoding_id = 2100;
pub const std_text_encoding_id_Big5HKSCS: std_text_encoding_id = 2101;
pub const std_text_encoding_id_IBM1047: std_text_encoding_id = 2102;
pub const std_text_encoding_id_PTCP154: std_text_encoding_id = 2103;
pub const std_text_encoding_id_Amiga1251: std_text_encoding_id = 2104;
pub const std_text_encoding_id_KOI7switched: std_text_encoding_id = 2105;
pub const std_text_encoding_id_BRF: std_text_encoding_id = 2106;
pub const std_text_encoding_id_TSCII: std_text_encoding_id = 2107;
pub const std_text_encoding_id_CP51932: std_text_encoding_id = 2108;
pub const std_text_encoding_id_windows874: std_text_encoding_id = 2109;
pub const std_text_encoding_id_windows1250: std_text_encoding_id = 2250;
pub const std_text_encoding_id_windows1251: std_text_encoding_id = 2251;
pub const std_text_encoding_id_windows1252: std_text_encoding_id = 2252;
pub const std_text_encoding_id_windows1253: std_text_encoding_id = 2253;
pub const std_text_encoding_id_windows1254: std_text_encoding_id = 2254;
pub const std_text_encoding_id_windows1255: std_text_encoding_id = 2255;
pub const std_text_encoding_id_windows1256: std_text_encoding_id = 2256;
pub const std_text_encoding_id_windows1257: std_text_encoding_id = 2257;
pub const std_text_encoding_id_windows1258: std_text_encoding_id = 2258;
pub const std_text_encoding_id_TIS620: std_text_encoding_id = 2259;
pub const std_text_encoding_id_CP50220: std_text_encoding_id = 2260;
pub fn operator_eq_46(
    a_: LvalueRef<Const<std_text_encoding>>,
    b_: LvalueRef<Const<std_text_encoding>>,
) -> bool {
    let a_ = a_.const_cast();
    let b_ = b_.const_cast();
    if (({ std_text_encoding::mib(LvalueRef::bind((a_).clone())) }) == std_text_encoding_id_other)
        && (({ std_text_encoding::mib(LvalueRef::bind((b_).clone())) })
            == std_text_encoding_id_other)
    {
        std::hint::cold_path();
        return {
            std_text_encoding::_S_comp(
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        array_field_ptr!(a_, _M_name),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        array_field_ptr!(b_, _M_name),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        };
    } else {
        return { { std_text_encoding::mib(LvalueRef::bind((a_).clone())) } } == {
            { std_text_encoding::mib(LvalueRef::bind((b_).clone())) }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_eq_47(
    encoding_: LvalueRef<Const<std_text_encoding>>,
    mut i_: std_text_encoding_id,
) -> bool {
    let encoding_ = encoding_.const_cast();
    return { { std_text_encoding::mib(LvalueRef::bind((encoding_).clone())) } } == { i_ };
}
thread_local!(
    static _S_reps_48: Value<Box<[std_text_encoding__Rep]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            std_text_encoding__Rep {
                _M_id: 1,
                _M_name: Ptr::<i8>::from_string_literal(b""),
            },
            std_text_encoding__Rep {
                _M_id: 2,
                _M_name: Ptr::<i8>::from_string_literal(b""),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"US-ASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-6"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ANSI_X3.4-1968"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ANSI_X3.4-1986"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_646.irv:1991"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-US"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"us"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM367"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"cp367"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"csASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 3,
                _M_name: Ptr::<i8>::from_string_literal(b"ASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-1:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-100"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"l1"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM819"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"CP819"),
            },
            std_text_encoding__Rep {
                _M_id: 4,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin1"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-2:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-101"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"latin2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"l2"),
            },
            std_text_encoding__Rep {
                _M_id: 5,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin2"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-3:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-109"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"latin3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"l3"),
            },
            std_text_encoding__Rep {
                _M_id: 6,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin3"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-4:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-110"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"latin4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"l4"),
            },
            std_text_encoding__Rep {
                _M_id: 7,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin4"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-5:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-144"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-5"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-5"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 8,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinCyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-127"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-6"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ECMA-114"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"ASMO-708"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"arabic"),
            },
            std_text_encoding__Rep {
                _M_id: 9,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinArabic"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-7:1987"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-126"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-7"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-7"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ELOT_928"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"ECMA-118"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"greek"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"greek8"),
            },
            std_text_encoding__Rep {
                _M_id: 10,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinGreek"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8:1988"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-138"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-8"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"hebrew"),
            },
            std_text_encoding__Rep {
                _M_id: 11,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatinHebrew"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-9:1989"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-148"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-9"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-9"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"latin5"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"l5"),
            },
            std_text_encoding__Rep {
                _M_id: 12,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin5"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-10"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-157"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"l6"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-10:1992"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOLatin6"),
            },
            std_text_encoding__Rep {
                _M_id: 13,
                _M_name: Ptr::<i8>::from_string_literal(b"latin6"),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_6937-2-add"),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-142"),
            },
            std_text_encoding__Rep {
                _M_id: 14,
                _M_name: Ptr::<i8>::from_string_literal(b"csISOTextComm"),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_X0201"),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: Ptr::<i8>::from_string_literal(b"X0201"),
            },
            std_text_encoding__Rep {
                _M_id: 15,
                _M_name: Ptr::<i8>::from_string_literal(b"csHalfWidthKatakana"),
            },
            std_text_encoding__Rep {
                _M_id: 16,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_Encoding"),
            },
            std_text_encoding__Rep {
                _M_id: 16,
                _M_name: Ptr::<i8>::from_string_literal(b"csJISEncoding"),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: Ptr::<i8>::from_string_literal(b"Shift_JIS"),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: Ptr::<i8>::from_string_literal(b"MS_Kanji"),
            },
            std_text_encoding__Rep {
                _M_id: 17,
                _M_name: Ptr::<i8>::from_string_literal(b"csShiftJIS"),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: Ptr::<i8>::from_string_literal(
                    b"Extended_UNIX_Code_Packed_Format_for_Japanese",
                ),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: Ptr::<i8>::from_string_literal(b"csEUCPkdFmtJapanese"),
            },
            std_text_encoding__Rep {
                _M_id: 18,
                _M_name: Ptr::<i8>::from_string_literal(b"EUC-JP"),
            },
            std_text_encoding__Rep {
                _M_id: 19,
                _M_name: Ptr::<i8>::from_string_literal(
                    b"Extended_UNIX_Code_Fixed_Width_for_Japanese",
                ),
            },
            std_text_encoding__Rep {
                _M_id: 19,
                _M_name: Ptr::<i8>::from_string_literal(b"csEUCFixWidJapanese"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"BS_4730"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-4"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-GB"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"gb"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"uk"),
            },
            std_text_encoding__Rep {
                _M_id: 20,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO4UnitedKingdom"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"SEN_850200_C"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-11"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-SE2"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"se2"),
            },
            std_text_encoding__Rep {
                _M_id: 21,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO11SwedishForNames"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"IT"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-15"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-IT"),
            },
            std_text_encoding__Rep {
                _M_id: 22,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO15Italian"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"ES"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-17"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-ES"),
            },
            std_text_encoding__Rep {
                _M_id: 23,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO17Spanish"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"DIN_66003"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-21"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"de"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-DE"),
            },
            std_text_encoding__Rep {
                _M_id: 24,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO21German"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"NS_4551-1"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-60"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-NO"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"no"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO60DanishNorwegian"),
            },
            std_text_encoding__Rep {
                _M_id: 25,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO60Norwegian1"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"NF_Z_62-010"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-69"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-FR"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"fr"),
            },
            std_text_encoding__Rep {
                _M_id: 26,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO69French"),
            },
            std_text_encoding__Rep {
                _M_id: 27,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UTF-1"),
            },
            std_text_encoding__Rep {
                _M_id: 27,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO10646UTF1"),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_646.basic:1983"),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: Ptr::<i8>::from_string_literal(b"ref"),
            },
            std_text_encoding__Rep {
                _M_id: 28,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO646basic1983"),
            },
            std_text_encoding__Rep {
                _M_id: 29,
                _M_name: Ptr::<i8>::from_string_literal(b"INVARIANT"),
            },
            std_text_encoding__Rep {
                _M_id: 29,
                _M_name: Ptr::<i8>::from_string_literal(b"csINVARIANT"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_646.irv:1983"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-2"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"irv"),
            },
            std_text_encoding__Rep {
                _M_id: 30,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2IntlRefVersion"),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: Ptr::<i8>::from_string_literal(b"NATS-SEFI"),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-8-1"),
            },
            std_text_encoding__Rep {
                _M_id: 31,
                _M_name: Ptr::<i8>::from_string_literal(b"csNATSSEFI"),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: Ptr::<i8>::from_string_literal(b"NATS-SEFI-ADD"),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-8-2"),
            },
            std_text_encoding__Rep {
                _M_id: 32,
                _M_name: Ptr::<i8>::from_string_literal(b"csNATSSEFIADD"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"SEN_850200_B"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-10"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"FI"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-FI"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-SE"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"se"),
            },
            std_text_encoding__Rep {
                _M_id: 35,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO10Swedish"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"KS_C_5601-1987"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-149"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"KS_C_5601-1989"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"KSC_5601"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"korean"),
            },
            std_text_encoding__Rep {
                _M_id: 36,
                _M_name: Ptr::<i8>::from_string_literal(b"csKSC56011987"),
            },
            std_text_encoding__Rep {
                _M_id: 37,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-KR"),
            },
            std_text_encoding__Rep {
                _M_id: 37,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022KR"),
            },
            std_text_encoding__Rep {
                _M_id: 38,
                _M_name: Ptr::<i8>::from_string_literal(b"EUC-KR"),
            },
            std_text_encoding__Rep {
                _M_id: 38,
                _M_name: Ptr::<i8>::from_string_literal(b"csEUCKR"),
            },
            std_text_encoding__Rep {
                _M_id: 39,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-JP"),
            },
            std_text_encoding__Rep {
                _M_id: 39,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022JP"),
            },
            std_text_encoding__Rep {
                _M_id: 40,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-JP-2"),
            },
            std_text_encoding__Rep {
                _M_id: 40,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022JP2"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6220-1969-jp"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6220-1969"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-13"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"katakana"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"x0201-7"),
            },
            std_text_encoding__Rep {
                _M_id: 41,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO13JISC6220jp"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6220-1969-ro"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-14"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"jp"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-JP"),
            },
            std_text_encoding__Rep {
                _M_id: 42,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO14JISC6220ro"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"PT"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-16"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-PT"),
            },
            std_text_encoding__Rep {
                _M_id: 43,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO16Portuguese"),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: Ptr::<i8>::from_string_literal(b"greek7-old"),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-18"),
            },
            std_text_encoding__Rep {
                _M_id: 44,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO18Greek7Old"),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: Ptr::<i8>::from_string_literal(b"latin-greek"),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-19"),
            },
            std_text_encoding__Rep {
                _M_id: 45,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO19LatinGreek"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"NF_Z_62-010_(1973)"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-25"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-FR1"),
            },
            std_text_encoding__Rep {
                _M_id: 46,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO25French"),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: Ptr::<i8>::from_string_literal(b"Latin-greek-1"),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-27"),
            },
            std_text_encoding__Rep {
                _M_id: 47,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO27LatinGreek1"),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_5427"),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-37"),
            },
            std_text_encoding__Rep {
                _M_id: 48,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO5427Cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6226-1978"),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-42"),
            },
            std_text_encoding__Rep {
                _M_id: 49,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO42JISC62261978"),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: Ptr::<i8>::from_string_literal(b"BS_viewdata"),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-47"),
            },
            std_text_encoding__Rep {
                _M_id: 50,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO47BSViewdata"),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: Ptr::<i8>::from_string_literal(b"INIS"),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-49"),
            },
            std_text_encoding__Rep {
                _M_id: 51,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO49INIS"),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: Ptr::<i8>::from_string_literal(b"INIS-8"),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-50"),
            },
            std_text_encoding__Rep {
                _M_id: 52,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO50INIS8"),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: Ptr::<i8>::from_string_literal(b"INIS-cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-51"),
            },
            std_text_encoding__Rep {
                _M_id: 53,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO51INISCyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_5427:1981"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-54"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO5427Cyrillic1981"),
            },
            std_text_encoding__Rep {
                _M_id: 54,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO54271981"),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_5428:1980"),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-55"),
            },
            std_text_encoding__Rep {
                _M_id: 55,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO5428Greek"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"GB_1988-80"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-57"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"cn"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CN"),
            },
            std_text_encoding__Rep {
                _M_id: 56,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO57GB1988"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"GB_2312-80"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-58"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"chinese"),
            },
            std_text_encoding__Rep {
                _M_id: 57,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO58GB231280"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"NS_4551-2"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-NO2"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-61"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"no2"),
            },
            std_text_encoding__Rep {
                _M_id: 58,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO61Norwegian2"),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: Ptr::<i8>::from_string_literal(b"videotex-suppl"),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-70"),
            },
            std_text_encoding__Rep {
                _M_id: 59,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO70VideotexSupp1"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"PT2"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-84"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-PT2"),
            },
            std_text_encoding__Rep {
                _M_id: 60,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO84Portuguese2"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"ES2"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-85"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-ES2"),
            },
            std_text_encoding__Rep {
                _M_id: 61,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO85Spanish2"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"MSZ_7795.3"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-86"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-HU"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"hu"),
            },
            std_text_encoding__Rep {
                _M_id: 62,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO86Hungarian"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6226-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-87"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"x0208"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_X0208-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 63,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO87JISX0208"),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: Ptr::<i8>::from_string_literal(b"greek7"),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-88"),
            },
            std_text_encoding__Rep {
                _M_id: 64,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88Greek7"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"ASMO_449"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_9036"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"arabic7"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-89"),
            },
            std_text_encoding__Rep {
                _M_id: 65,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO89ASMO449"),
            },
            std_text_encoding__Rep {
                _M_id: 66,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-90"),
            },
            std_text_encoding__Rep {
                _M_id: 66,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO90"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-a"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-91"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-a"),
            },
            std_text_encoding__Rep {
                _M_id: 67,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO91JISC62291984a"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-b"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-92"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-JP-OCR-B"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-b"),
            },
            std_text_encoding__Rep {
                _M_id: 68,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO92JISC62991984b"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-b-add"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-93"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-b-add"),
            },
            std_text_encoding__Rep {
                _M_id: 69,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO93JIS62291984badd"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-hand"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-94"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-hand"),
            },
            std_text_encoding__Rep {
                _M_id: 70,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO94JIS62291984hand"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-hand-add"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-95"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"jp-ocr-hand-add"),
            },
            std_text_encoding__Rep {
                _M_id: 71,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO95JIS62291984handadd"),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_C6229-1984-kana"),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-96"),
            },
            std_text_encoding__Rep {
                _M_id: 72,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO96JISC62291984kana"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_2033-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-98"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"e13b"),
            },
            std_text_encoding__Rep {
                _M_id: 73,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2033"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"ANSI_X3.110-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-99"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_T500-1983"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"NAPLPS"),
            },
            std_text_encoding__Rep {
                _M_id: 74,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO99NAPLPS"),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: Ptr::<i8>::from_string_literal(b"T.61-7bit"),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-102"),
            },
            std_text_encoding__Rep {
                _M_id: 75,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO102T617bit"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"T.61-8bit"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"T.61"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-103"),
            },
            std_text_encoding__Rep {
                _M_id: 76,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO103T618bit"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"ECMA-cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-111"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI8-E"),
            },
            std_text_encoding__Rep {
                _M_id: 77,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO111ECMACyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_Z243.4-1985-1"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-121"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CA"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"csa7-1"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"csa71"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"ca"),
            },
            std_text_encoding__Rep {
                _M_id: 78,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO121Canadian1"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_Z243.4-1985-2"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-122"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CA2"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"csa7-2"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"csa72"),
            },
            std_text_encoding__Rep {
                _M_id: 79,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO122Canadian2"),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: Ptr::<i8>::from_string_literal(b"CSA_Z243.4-1985-gr"),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-123"),
            },
            std_text_encoding__Rep {
                _M_id: 80,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO123CSAZ24341985gr"),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6-E"),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88596E"),
            },
            std_text_encoding__Rep {
                _M_id: 81,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-6-E"),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-6-I"),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88596I"),
            },
            std_text_encoding__Rep {
                _M_id: 82,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-6-I"),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: Ptr::<i8>::from_string_literal(b"T.101-G2"),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-128"),
            },
            std_text_encoding__Rep {
                _M_id: 83,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO128T101G2"),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8-E"),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88598E"),
            },
            std_text_encoding__Rep {
                _M_id: 84,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-8-E"),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-8-I"),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO88598I"),
            },
            std_text_encoding__Rep {
                _M_id: 85,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-8-I"),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: Ptr::<i8>::from_string_literal(b"CSN_369103"),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-139"),
            },
            std_text_encoding__Rep {
                _M_id: 86,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO139CSN369103"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"JUS_I.B1.002"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-141"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-YU"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"js"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"yu"),
            },
            std_text_encoding__Rep {
                _M_id: 87,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO141JUSIB1002"),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: Ptr::<i8>::from_string_literal(b"IEC_P27-1"),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-143"),
            },
            std_text_encoding__Rep {
                _M_id: 88,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO143IECP271"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"JUS_I.B1.003-serb"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-146"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"serbian"),
            },
            std_text_encoding__Rep {
                _M_id: 89,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO146Serbian"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"JUS_I.B1.003-mac"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"macedonian"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-147"),
            },
            std_text_encoding__Rep {
                _M_id: 90,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO147Macedonian"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"greek-ccitt"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-150"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO150"),
            },
            std_text_encoding__Rep {
                _M_id: 91,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO150GreekCCITT"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"NC_NC00-10:81"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"cuba"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-151"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-CU"),
            },
            std_text_encoding__Rep {
                _M_id: 92,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO151Cuba"),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_6937-2-25"),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-152"),
            },
            std_text_encoding__Rep {
                _M_id: 93,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO6937Add"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"GOST_19768-74"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"ST_SEV_358-88"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-153"),
            },
            std_text_encoding__Rep {
                _M_id: 94,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO153GOST1976874"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-supp"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-154"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"latin1-2-5"),
            },
            std_text_encoding__Rep {
                _M_id: 95,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO8859Supp"),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_10367-box"),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-155"),
            },
            std_text_encoding__Rep {
                _M_id: 96,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO10367Box"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"latin-lap"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"lap"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-158"),
            },
            std_text_encoding__Rep {
                _M_id: 97,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO158Lap"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"JIS_X0212-1990"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"x0212"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-159"),
            },
            std_text_encoding__Rep {
                _M_id: 98,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO159JISX02121990"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"DS_2089"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"DS2089"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-DK"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"dk"),
            },
            std_text_encoding__Rep {
                _M_id: 99,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO646Danish"),
            },
            std_text_encoding__Rep {
                _M_id: 100,
                _M_name: Ptr::<i8>::from_string_literal(b"us-dk"),
            },
            std_text_encoding__Rep {
                _M_id: 100,
                _M_name: Ptr::<i8>::from_string_literal(b"csUSDK"),
            },
            std_text_encoding__Rep {
                _M_id: 101,
                _M_name: Ptr::<i8>::from_string_literal(b"dk-us"),
            },
            std_text_encoding__Rep {
                _M_id: 101,
                _M_name: Ptr::<i8>::from_string_literal(b"csDKUS"),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: Ptr::<i8>::from_string_literal(b"KSC5636"),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO646-KR"),
            },
            std_text_encoding__Rep {
                _M_id: 102,
                _M_name: Ptr::<i8>::from_string_literal(b"csKSC5636"),
            },
            std_text_encoding__Rep {
                _M_id: 103,
                _M_name: Ptr::<i8>::from_string_literal(b"UNICODE-1-1-UTF-7"),
            },
            std_text_encoding__Rep {
                _M_id: 103,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicode11UTF7"),
            },
            std_text_encoding__Rep {
                _M_id: 104,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-CN"),
            },
            std_text_encoding__Rep {
                _M_id: 104,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022CN"),
            },
            std_text_encoding__Rep {
                _M_id: 105,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-2022-CN-EXT"),
            },
            std_text_encoding__Rep {
                _M_id: 105,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO2022CNEXT"),
            },
            std_text_encoding__Rep {
                _M_id: 106,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-8"),
            },
            std_text_encoding__Rep {
                _M_id: 106,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF8"),
            },
            std_text_encoding__Rep {
                _M_id: 109,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-13"),
            },
            std_text_encoding__Rep {
                _M_id: 109,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885913"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-14"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-199"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-14:1998"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-14"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"latin8"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-celtic"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"l8"),
            },
            std_text_encoding__Rep {
                _M_id: 110,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885914"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-15"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-15"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"Latin-9"),
            },
            std_text_encoding__Rep {
                _M_id: 111,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885915"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-16"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"iso-ir-226"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-16:2001"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_8859-16"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"latin10"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"l10"),
            },
            std_text_encoding__Rep {
                _M_id: 112,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO885916"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"GBK"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"CP936"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"MS936"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-936"),
            },
            std_text_encoding__Rep {
                _M_id: 113,
                _M_name: Ptr::<i8>::from_string_literal(b"csGBK"),
            },
            std_text_encoding__Rep {
                _M_id: 114,
                _M_name: Ptr::<i8>::from_string_literal(b"GB18030"),
            },
            std_text_encoding__Rep {
                _M_id: 114,
                _M_name: Ptr::<i8>::from_string_literal(b"csGB18030"),
            },
            std_text_encoding__Rep {
                _M_id: 115,
                _M_name: Ptr::<i8>::from_string_literal(b"OSD_EBCDIC_DF04_15"),
            },
            std_text_encoding__Rep {
                _M_id: 115,
                _M_name: Ptr::<i8>::from_string_literal(b"csOSDEBCDICDF0415"),
            },
            std_text_encoding__Rep {
                _M_id: 116,
                _M_name: Ptr::<i8>::from_string_literal(b"OSD_EBCDIC_DF03_IRV"),
            },
            std_text_encoding__Rep {
                _M_id: 116,
                _M_name: Ptr::<i8>::from_string_literal(b"csOSDEBCDICDF03IRV"),
            },
            std_text_encoding__Rep {
                _M_id: 117,
                _M_name: Ptr::<i8>::from_string_literal(b"OSD_EBCDIC_DF04_1"),
            },
            std_text_encoding__Rep {
                _M_id: 117,
                _M_name: Ptr::<i8>::from_string_literal(b"csOSDEBCDICDF041"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-11548-1"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_11548-1"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO_TR_11548-1"),
            },
            std_text_encoding__Rep {
                _M_id: 118,
                _M_name: Ptr::<i8>::from_string_literal(b"csISO115481"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"KZ-1048"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"STRK1048-2002"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"RK1048"),
            },
            std_text_encoding__Rep {
                _M_id: 119,
                _M_name: Ptr::<i8>::from_string_literal(b"csKZ1048"),
            },
            std_text_encoding__Rep {
                _M_id: 1000,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UCS-2"),
            },
            std_text_encoding__Rep {
                _M_id: 1000,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicode"),
            },
            std_text_encoding__Rep {
                _M_id: 1001,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UCS-4"),
            },
            std_text_encoding__Rep {
                _M_id: 1001,
                _M_name: Ptr::<i8>::from_string_literal(b"csUCS4"),
            },
            std_text_encoding__Rep {
                _M_id: 1002,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-UCS-Basic"),
            },
            std_text_encoding__Rep {
                _M_id: 1002,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeASCII"),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-Unicode-Latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeLatin1"),
            },
            std_text_encoding__Rep {
                _M_id: 1003,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646"),
            },
            std_text_encoding__Rep {
                _M_id: 1004,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-10646-J-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1004,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeJapanese"),
            },
            std_text_encoding__Rep {
                _M_id: 1005,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1261"),
            },
            std_text_encoding__Rep {
                _M_id: 1005,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1261"),
            },
            std_text_encoding__Rep {
                _M_id: 1006,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1268"),
            },
            std_text_encoding__Rep {
                _M_id: 1006,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1268"),
            },
            std_text_encoding__Rep {
                _M_id: 1007,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1276"),
            },
            std_text_encoding__Rep {
                _M_id: 1007,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1276"),
            },
            std_text_encoding__Rep {
                _M_id: 1008,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1264"),
            },
            std_text_encoding__Rep {
                _M_id: 1008,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1264"),
            },
            std_text_encoding__Rep {
                _M_id: 1009,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-Unicode-IBM-1265"),
            },
            std_text_encoding__Rep {
                _M_id: 1009,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicodeIBM1265"),
            },
            std_text_encoding__Rep {
                _M_id: 1010,
                _M_name: Ptr::<i8>::from_string_literal(b"UNICODE-1-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1010,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnicode11"),
            },
            std_text_encoding__Rep {
                _M_id: 1011,
                _M_name: Ptr::<i8>::from_string_literal(b"SCSU"),
            },
            std_text_encoding__Rep {
                _M_id: 1011,
                _M_name: Ptr::<i8>::from_string_literal(b"csSCSU"),
            },
            std_text_encoding__Rep {
                _M_id: 1012,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-7"),
            },
            std_text_encoding__Rep {
                _M_id: 1012,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF7"),
            },
            std_text_encoding__Rep {
                _M_id: 1013,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-16BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1013,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF16BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1014,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-16LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1014,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF16LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1015,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-16"),
            },
            std_text_encoding__Rep {
                _M_id: 1015,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF16"),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: Ptr::<i8>::from_string_literal(b"CESU-8"),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: Ptr::<i8>::from_string_literal(b"csCESU8"),
            },
            std_text_encoding__Rep {
                _M_id: 1016,
                _M_name: Ptr::<i8>::from_string_literal(b"csCESU-8"),
            },
            std_text_encoding__Rep {
                _M_id: 1017,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-32"),
            },
            std_text_encoding__Rep {
                _M_id: 1017,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF32"),
            },
            std_text_encoding__Rep {
                _M_id: 1018,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-32BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1018,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF32BE"),
            },
            std_text_encoding__Rep {
                _M_id: 1019,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-32LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1019,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF32LE"),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: Ptr::<i8>::from_string_literal(b"BOCU-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: Ptr::<i8>::from_string_literal(b"csBOCU1"),
            },
            std_text_encoding__Rep {
                _M_id: 1020,
                _M_name: Ptr::<i8>::from_string_literal(b"csBOCU-1"),
            },
            std_text_encoding__Rep {
                _M_id: 1021,
                _M_name: Ptr::<i8>::from_string_literal(b"UTF-7-IMAP"),
            },
            std_text_encoding__Rep {
                _M_id: 1021,
                _M_name: Ptr::<i8>::from_string_literal(b"csUTF7IMAP"),
            },
            std_text_encoding__Rep {
                _M_id: 2000,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-1-Windows-3.0-Latin-1"),
            },
            std_text_encoding__Rep {
                _M_id: 2000,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows30Latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 2001,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-1-Windows-3.1-Latin-1"),
            },
            std_text_encoding__Rep {
                _M_id: 2001,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31Latin1"),
            },
            std_text_encoding__Rep {
                _M_id: 2002,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-2-Windows-Latin-2"),
            },
            std_text_encoding__Rep {
                _M_id: 2002,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31Latin2"),
            },
            std_text_encoding__Rep {
                _M_id: 2003,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-9-Windows-Latin-5"),
            },
            std_text_encoding__Rep {
                _M_id: 2003,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31Latin5"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"hp-roman8"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"roman8"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"r8"),
            },
            std_text_encoding__Rep {
                _M_id: 2004,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPRoman8"),
            },
            std_text_encoding__Rep {
                _M_id: 2005,
                _M_name: Ptr::<i8>::from_string_literal(b"Adobe-Standard-Encoding"),
            },
            std_text_encoding__Rep {
                _M_id: 2005,
                _M_name: Ptr::<i8>::from_string_literal(b"csAdobeStandardEncoding"),
            },
            std_text_encoding__Rep {
                _M_id: 2006,
                _M_name: Ptr::<i8>::from_string_literal(b"Ventura-US"),
            },
            std_text_encoding__Rep {
                _M_id: 2006,
                _M_name: Ptr::<i8>::from_string_literal(b"csVenturaUS"),
            },
            std_text_encoding__Rep {
                _M_id: 2007,
                _M_name: Ptr::<i8>::from_string_literal(b"Ventura-International"),
            },
            std_text_encoding__Rep {
                _M_id: 2007,
                _M_name: Ptr::<i8>::from_string_literal(b"csVenturaInternational"),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: Ptr::<i8>::from_string_literal(b"DEC-MCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: Ptr::<i8>::from_string_literal(b"dec"),
            },
            std_text_encoding__Rep {
                _M_id: 2008,
                _M_name: Ptr::<i8>::from_string_literal(b"csDECMCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM850"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"cp850"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"850"),
            },
            std_text_encoding__Rep {
                _M_id: 2009,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC850Multilingual"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM852"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"cp852"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"852"),
            },
            std_text_encoding__Rep {
                _M_id: 2010,
                _M_name: Ptr::<i8>::from_string_literal(b"csPCp852"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM437"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"cp437"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"437"),
            },
            std_text_encoding__Rep {
                _M_id: 2011,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC8CodePage437"),
            },
            std_text_encoding__Rep {
                _M_id: 2012,
                _M_name: Ptr::<i8>::from_string_literal(b"PC8-Danish-Norwegian"),
            },
            std_text_encoding__Rep {
                _M_id: 2012,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC8DanishNorwegian"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM862"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"cp862"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"862"),
            },
            std_text_encoding__Rep {
                _M_id: 2013,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC862LatinHebrew"),
            },
            std_text_encoding__Rep {
                _M_id: 2014,
                _M_name: Ptr::<i8>::from_string_literal(b"PC8-Turkish"),
            },
            std_text_encoding__Rep {
                _M_id: 2014,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC8Turkish"),
            },
            std_text_encoding__Rep {
                _M_id: 2015,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM-Symbols"),
            },
            std_text_encoding__Rep {
                _M_id: 2015,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBMSymbols"),
            },
            std_text_encoding__Rep {
                _M_id: 2016,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM-Thai"),
            },
            std_text_encoding__Rep {
                _M_id: 2016,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBMThai"),
            },
            std_text_encoding__Rep {
                _M_id: 2017,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-Legal"),
            },
            std_text_encoding__Rep {
                _M_id: 2017,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPLegal"),
            },
            std_text_encoding__Rep {
                _M_id: 2018,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-Pi-font"),
            },
            std_text_encoding__Rep {
                _M_id: 2018,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPPiFont"),
            },
            std_text_encoding__Rep {
                _M_id: 2019,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-Math8"),
            },
            std_text_encoding__Rep {
                _M_id: 2019,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPMath8"),
            },
            std_text_encoding__Rep {
                _M_id: 2020,
                _M_name: Ptr::<i8>::from_string_literal(b"Adobe-Symbol-Encoding"),
            },
            std_text_encoding__Rep {
                _M_id: 2020,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPPSMath"),
            },
            std_text_encoding__Rep {
                _M_id: 2021,
                _M_name: Ptr::<i8>::from_string_literal(b"HP-DeskTop"),
            },
            std_text_encoding__Rep {
                _M_id: 2021,
                _M_name: Ptr::<i8>::from_string_literal(b"csHPDesktop"),
            },
            std_text_encoding__Rep {
                _M_id: 2022,
                _M_name: Ptr::<i8>::from_string_literal(b"Ventura-Math"),
            },
            std_text_encoding__Rep {
                _M_id: 2022,
                _M_name: Ptr::<i8>::from_string_literal(b"csVenturaMath"),
            },
            std_text_encoding__Rep {
                _M_id: 2023,
                _M_name: Ptr::<i8>::from_string_literal(b"Microsoft-Publishing"),
            },
            std_text_encoding__Rep {
                _M_id: 2023,
                _M_name: Ptr::<i8>::from_string_literal(b"csMicrosoftPublishing"),
            },
            std_text_encoding__Rep {
                _M_id: 2024,
                _M_name: Ptr::<i8>::from_string_literal(b"Windows-31J"),
            },
            std_text_encoding__Rep {
                _M_id: 2024,
                _M_name: Ptr::<i8>::from_string_literal(b"csWindows31J"),
            },
            std_text_encoding__Rep {
                _M_id: 2025,
                _M_name: Ptr::<i8>::from_string_literal(b"GB2312"),
            },
            std_text_encoding__Rep {
                _M_id: 2025,
                _M_name: Ptr::<i8>::from_string_literal(b"csGB2312"),
            },
            std_text_encoding__Rep {
                _M_id: 2026,
                _M_name: Ptr::<i8>::from_string_literal(b"Big5"),
            },
            std_text_encoding__Rep {
                _M_id: 2026,
                _M_name: Ptr::<i8>::from_string_literal(b"csBig5"),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: Ptr::<i8>::from_string_literal(b"macintosh"),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: Ptr::<i8>::from_string_literal(b"mac"),
            },
            std_text_encoding__Rep {
                _M_id: 2027,
                _M_name: Ptr::<i8>::from_string_literal(b"csMacintosh"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM037"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"cp037"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-us"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ca"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-wt"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-nl"),
            },
            std_text_encoding__Rep {
                _M_id: 2028,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM037"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM038"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-INT"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"cp038"),
            },
            std_text_encoding__Rep {
                _M_id: 2029,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM038"),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM273"),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: Ptr::<i8>::from_string_literal(b"CP273"),
            },
            std_text_encoding__Rep {
                _M_id: 2030,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM273"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM274"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-BE"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"CP274"),
            },
            std_text_encoding__Rep {
                _M_id: 2031,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM274"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM275"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-BR"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"cp275"),
            },
            std_text_encoding__Rep {
                _M_id: 2032,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM275"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM277"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-CP-DK"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-CP-NO"),
            },
            std_text_encoding__Rep {
                _M_id: 2033,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM277"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM278"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"CP278"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-fi"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-se"),
            },
            std_text_encoding__Rep {
                _M_id: 2034,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM278"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM280"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"CP280"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-it"),
            },
            std_text_encoding__Rep {
                _M_id: 2035,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM280"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM281"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-JP-E"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"cp281"),
            },
            std_text_encoding__Rep {
                _M_id: 2036,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM281"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM284"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"CP284"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-es"),
            },
            std_text_encoding__Rep {
                _M_id: 2037,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM284"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM285"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"CP285"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-gb"),
            },
            std_text_encoding__Rep {
                _M_id: 2038,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM285"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM290"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"cp290"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-JP-kana"),
            },
            std_text_encoding__Rep {
                _M_id: 2039,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM290"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM297"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"cp297"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-fr"),
            },
            std_text_encoding__Rep {
                _M_id: 2040,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM297"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM420"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"cp420"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ar1"),
            },
            std_text_encoding__Rep {
                _M_id: 2041,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM420"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM423"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"cp423"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-gr"),
            },
            std_text_encoding__Rep {
                _M_id: 2042,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM423"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM424"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"cp424"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-he"),
            },
            std_text_encoding__Rep {
                _M_id: 2043,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM424"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM500"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"CP500"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-be"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ch"),
            },
            std_text_encoding__Rep {
                _M_id: 2044,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM500"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM851"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"cp851"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"851"),
            },
            std_text_encoding__Rep {
                _M_id: 2045,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM851"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM855"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"cp855"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"855"),
            },
            std_text_encoding__Rep {
                _M_id: 2046,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM855"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM857"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"cp857"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"857"),
            },
            std_text_encoding__Rep {
                _M_id: 2047,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM857"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM860"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"cp860"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"860"),
            },
            std_text_encoding__Rep {
                _M_id: 2048,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM860"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM861"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"cp861"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"861"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"cp-is"),
            },
            std_text_encoding__Rep {
                _M_id: 2049,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM861"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM863"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"cp863"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"863"),
            },
            std_text_encoding__Rep {
                _M_id: 2050,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM863"),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM864"),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: Ptr::<i8>::from_string_literal(b"cp864"),
            },
            std_text_encoding__Rep {
                _M_id: 2051,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM864"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM865"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"cp865"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"865"),
            },
            std_text_encoding__Rep {
                _M_id: 2052,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM865"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM868"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"CP868"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"cp-ar"),
            },
            std_text_encoding__Rep {
                _M_id: 2053,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM868"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM869"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"cp869"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"869"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"cp-gr"),
            },
            std_text_encoding__Rep {
                _M_id: 2054,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM869"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM870"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"CP870"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-roece"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-yu"),
            },
            std_text_encoding__Rep {
                _M_id: 2055,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM870"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM871"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"CP871"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-is"),
            },
            std_text_encoding__Rep {
                _M_id: 2056,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM871"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM880"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"cp880"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-Cyrillic"),
            },
            std_text_encoding__Rep {
                _M_id: 2057,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM880"),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM891"),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: Ptr::<i8>::from_string_literal(b"cp891"),
            },
            std_text_encoding__Rep {
                _M_id: 2058,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM891"),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM903"),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: Ptr::<i8>::from_string_literal(b"cp903"),
            },
            std_text_encoding__Rep {
                _M_id: 2059,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM903"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM904"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"cp904"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"904"),
            },
            std_text_encoding__Rep {
                _M_id: 2060,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBBM904"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM905"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"CP905"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-tr"),
            },
            std_text_encoding__Rep {
                _M_id: 2061,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM905"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM918"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"CP918"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-cp-ar2"),
            },
            std_text_encoding__Rep {
                _M_id: 2062,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM918"),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM1026"),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: Ptr::<i8>::from_string_literal(b"CP1026"),
            },
            std_text_encoding__Rep {
                _M_id: 2063,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM1026"),
            },
            std_text_encoding__Rep {
                _M_id: 2064,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-AT-DE"),
            },
            std_text_encoding__Rep {
                _M_id: 2064,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBMEBCDICATDE"),
            },
            std_text_encoding__Rep {
                _M_id: 2065,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-AT-DE-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2065,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICATDEA"),
            },
            std_text_encoding__Rep {
                _M_id: 2066,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-CA-FR"),
            },
            std_text_encoding__Rep {
                _M_id: 2066,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICCAFR"),
            },
            std_text_encoding__Rep {
                _M_id: 2067,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-DK-NO"),
            },
            std_text_encoding__Rep {
                _M_id: 2067,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICDKNO"),
            },
            std_text_encoding__Rep {
                _M_id: 2068,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-DK-NO-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2068,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICDKNOA"),
            },
            std_text_encoding__Rep {
                _M_id: 2069,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-FI-SE"),
            },
            std_text_encoding__Rep {
                _M_id: 2069,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICFISE"),
            },
            std_text_encoding__Rep {
                _M_id: 2070,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-FI-SE-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2070,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICFISEA"),
            },
            std_text_encoding__Rep {
                _M_id: 2071,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-FR"),
            },
            std_text_encoding__Rep {
                _M_id: 2071,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICFR"),
            },
            std_text_encoding__Rep {
                _M_id: 2072,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-IT"),
            },
            std_text_encoding__Rep {
                _M_id: 2072,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICIT"),
            },
            std_text_encoding__Rep {
                _M_id: 2073,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-PT"),
            },
            std_text_encoding__Rep {
                _M_id: 2073,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICPT"),
            },
            std_text_encoding__Rep {
                _M_id: 2074,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-ES"),
            },
            std_text_encoding__Rep {
                _M_id: 2074,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICES"),
            },
            std_text_encoding__Rep {
                _M_id: 2075,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-ES-A"),
            },
            std_text_encoding__Rep {
                _M_id: 2075,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICESA"),
            },
            std_text_encoding__Rep {
                _M_id: 2076,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-ES-S"),
            },
            std_text_encoding__Rep {
                _M_id: 2076,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICESS"),
            },
            std_text_encoding__Rep {
                _M_id: 2077,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-UK"),
            },
            std_text_encoding__Rep {
                _M_id: 2077,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICUK"),
            },
            std_text_encoding__Rep {
                _M_id: 2078,
                _M_name: Ptr::<i8>::from_string_literal(b"EBCDIC-US"),
            },
            std_text_encoding__Rep {
                _M_id: 2078,
                _M_name: Ptr::<i8>::from_string_literal(b"csEBCDICUS"),
            },
            std_text_encoding__Rep {
                _M_id: 2079,
                _M_name: Ptr::<i8>::from_string_literal(b"UNKNOWN-8BIT"),
            },
            std_text_encoding__Rep {
                _M_id: 2079,
                _M_name: Ptr::<i8>::from_string_literal(b"csUnknown8BiT"),
            },
            std_text_encoding__Rep {
                _M_id: 2080,
                _M_name: Ptr::<i8>::from_string_literal(b"MNEMONIC"),
            },
            std_text_encoding__Rep {
                _M_id: 2080,
                _M_name: Ptr::<i8>::from_string_literal(b"csMnemonic"),
            },
            std_text_encoding__Rep {
                _M_id: 2081,
                _M_name: Ptr::<i8>::from_string_literal(b"MNEM"),
            },
            std_text_encoding__Rep {
                _M_id: 2081,
                _M_name: Ptr::<i8>::from_string_literal(b"csMnem"),
            },
            std_text_encoding__Rep {
                _M_id: 2082,
                _M_name: Ptr::<i8>::from_string_literal(b"VISCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2082,
                _M_name: Ptr::<i8>::from_string_literal(b"csVISCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2083,
                _M_name: Ptr::<i8>::from_string_literal(b"VIQR"),
            },
            std_text_encoding__Rep {
                _M_id: 2083,
                _M_name: Ptr::<i8>::from_string_literal(b"csVIQR"),
            },
            std_text_encoding__Rep {
                _M_id: 2084,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI8-R"),
            },
            std_text_encoding__Rep {
                _M_id: 2084,
                _M_name: Ptr::<i8>::from_string_literal(b"csKOI8R"),
            },
            std_text_encoding__Rep {
                _M_id: 2085,
                _M_name: Ptr::<i8>::from_string_literal(b"HZ-GB-2312"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM866"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"cp866"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"866"),
            },
            std_text_encoding__Rep {
                _M_id: 2086,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM866"),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM775"),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: Ptr::<i8>::from_string_literal(b"cp775"),
            },
            std_text_encoding__Rep {
                _M_id: 2087,
                _M_name: Ptr::<i8>::from_string_literal(b"csPC775Baltic"),
            },
            std_text_encoding__Rep {
                _M_id: 2088,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI8-U"),
            },
            std_text_encoding__Rep {
                _M_id: 2088,
                _M_name: Ptr::<i8>::from_string_literal(b"csKOI8U"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"CP00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"PC-Multilingual-850+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2089,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM00858"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"CP00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-Latin9--euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2090,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM00924"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-us-37+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2091,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01140"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-de-273+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2092,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01141"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-dk-277+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-no-277+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2093,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01142"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-fi-278+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-se-278+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2094,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01143"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-it-280+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2095,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01144"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-es-284+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2096,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01145"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-gb-285+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2097,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01146"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-fr-297+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2098,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01147"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-international-500+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2099,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01148"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"CCSID01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"CP01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"ebcdic-is-871+euro"),
            },
            std_text_encoding__Rep {
                _M_id: 2100,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM01149"),
            },
            std_text_encoding__Rep {
                _M_id: 2101,
                _M_name: Ptr::<i8>::from_string_literal(b"Big5-HKSCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2101,
                _M_name: Ptr::<i8>::from_string_literal(b"csBig5HKSCS"),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM1047"),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: Ptr::<i8>::from_string_literal(b"IBM-1047"),
            },
            std_text_encoding__Rep {
                _M_id: 2102,
                _M_name: Ptr::<i8>::from_string_literal(b"csIBM1047"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"PTCP154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"csPTCP154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"PT154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"CP154"),
            },
            std_text_encoding__Rep {
                _M_id: 2103,
                _M_name: Ptr::<i8>::from_string_literal(b"Cyrillic-Asian"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Amiga-1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Ami1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Amiga1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"Ami-1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"csAmiga1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"(Aliases"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"are"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"provided"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"for"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"historical"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"reasons"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"and"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"should"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"not"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"be"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"used)"),
            },
            std_text_encoding__Rep {
                _M_id: 2104,
                _M_name: Ptr::<i8>::from_string_literal(b"[Malyshev]"),
            },
            std_text_encoding__Rep {
                _M_id: 2105,
                _M_name: Ptr::<i8>::from_string_literal(b"KOI7-switched"),
            },
            std_text_encoding__Rep {
                _M_id: 2105,
                _M_name: Ptr::<i8>::from_string_literal(b"csKOI7switched"),
            },
            std_text_encoding__Rep {
                _M_id: 2106,
                _M_name: Ptr::<i8>::from_string_literal(b"BRF"),
            },
            std_text_encoding__Rep {
                _M_id: 2106,
                _M_name: Ptr::<i8>::from_string_literal(b"csBRF"),
            },
            std_text_encoding__Rep {
                _M_id: 2107,
                _M_name: Ptr::<i8>::from_string_literal(b"TSCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2107,
                _M_name: Ptr::<i8>::from_string_literal(b"csTSCII"),
            },
            std_text_encoding__Rep {
                _M_id: 2108,
                _M_name: Ptr::<i8>::from_string_literal(b"CP51932"),
            },
            std_text_encoding__Rep {
                _M_id: 2108,
                _M_name: Ptr::<i8>::from_string_literal(b"csCP51932"),
            },
            std_text_encoding__Rep {
                _M_id: 2109,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-874"),
            },
            std_text_encoding__Rep {
                _M_id: 2109,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows874"),
            },
            std_text_encoding__Rep {
                _M_id: 2250,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1250"),
            },
            std_text_encoding__Rep {
                _M_id: 2250,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1250"),
            },
            std_text_encoding__Rep {
                _M_id: 2251,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2251,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1251"),
            },
            std_text_encoding__Rep {
                _M_id: 2252,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1252"),
            },
            std_text_encoding__Rep {
                _M_id: 2252,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1252"),
            },
            std_text_encoding__Rep {
                _M_id: 2253,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1253"),
            },
            std_text_encoding__Rep {
                _M_id: 2253,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1253"),
            },
            std_text_encoding__Rep {
                _M_id: 2254,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1254"),
            },
            std_text_encoding__Rep {
                _M_id: 2254,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1254"),
            },
            std_text_encoding__Rep {
                _M_id: 2255,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1255"),
            },
            std_text_encoding__Rep {
                _M_id: 2255,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1255"),
            },
            std_text_encoding__Rep {
                _M_id: 2256,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1256"),
            },
            std_text_encoding__Rep {
                _M_id: 2256,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1256"),
            },
            std_text_encoding__Rep {
                _M_id: 2257,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1257"),
            },
            std_text_encoding__Rep {
                _M_id: 2257,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1257"),
            },
            std_text_encoding__Rep {
                _M_id: 2258,
                _M_name: Ptr::<i8>::from_string_literal(b"windows-1258"),
            },
            std_text_encoding__Rep {
                _M_id: 2258,
                _M_name: Ptr::<i8>::from_string_literal(b"cswindows1258"),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: Ptr::<i8>::from_string_literal(b"TIS-620"),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: Ptr::<i8>::from_string_literal(b"csTIS620"),
            },
            std_text_encoding__Rep {
                _M_id: 2259,
                _M_name: Ptr::<i8>::from_string_literal(b"ISO-8859-11"),
            },
            std_text_encoding__Rep {
                _M_id: 2260,
                _M_name: Ptr::<i8>::from_string_literal(b"CP50220"),
            },
            std_text_encoding__Rep {
                _M_id: 2260,
                _M_name: Ptr::<i8>::from_string_literal(b"csCP50220"),
            },
            std_text_encoding__Rep {
                _M_id: 9999,
                _M_name: Ptr::<i8>::null(),
            },
        ])));
);
pub fn operator_lt_49(r_: LvalueRef<Const<std_text_encoding__Rep>>, mut m_: i32) -> bool {
    let r_ = r_.const_cast();
    return { field!(r_, _M_id).read() } < { m_ };
}
pub fn operator_eq_50(
    r_: LvalueRef<Const<std_text_encoding__Rep>>,
    mut name_: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let r_ = r_.const_cast();
    return {
        operator_eq_31(
            {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    field!(r_, _M_name).cloned(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            name_,
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std_text_encoding__Rep {
    #[offset(0)]
    pub _M_id: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub _M_name: Ptr<i8>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_text_encoding_aliases_view__Sentinel {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_text_encoding_aliases_view {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_text_encoding_aliases_view_,
    #[offset(0)]
    #[byte_size(8)]
    _M_begin: Ptr<std_text_encoding__Rep>,
}
impl std_text_encoding_aliases_view {
    pub fn end(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view__Sentinel {
        let this = this.const_cast();
        return <std_text_encoding_aliases_view__Sentinel>::default();
    }
    fn constructor_1(this: Ptr<Self>, mut r_: Ptr<std_text_encoding__Rep>) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_text_encoding_aliases_view_>::default());
        field!(this, _M_begin).write((r_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(72)]
pub struct std_text_encoding {
    #[offset(0)]
    #[byte_size(8)]
    _M_rep: Ptr<std_text_encoding__Rep>,
    #[offset(8)]
    #[byte_size(64)]
    #[array_len(64)]
    _M_name: Box<[i8]>,
}
impl std_text_encoding {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        enc_: std_basic_string_view_char__std_char_traits_char__,
    ) {
        let enc_: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(enc_));
        field!(this, _M_rep)
            .write({ std_text_encoding::_S_find_name({ (*enc_.borrow()).clone() }) });
        field!(this, _M_name).write(Box::<[_]>::from([0_i8; 64]));
        {
            std_basic_string_view_char__std_char_traits_char__::copy(
                LvalueRef::bind(enc_.as_pointer()),
                array_field_ptr!(this, _M_name),
                63 as usize,
                0_usize,
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, mut i_: std_text_encoding_id) {
        field!(this, _M_rep).write({ std_text_encoding::_S_find_id(i_) });
        field!(this, _M_name).write(Box::<[_]>::from([0_i8; 64]));
        {
            object!(
                name_,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    field!(field!(this, _M_rep).cloned(), _M_name).cloned()
                )
            );
            if !({
                std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                    name_.as_pointer(),
                ))
            }) {
                {
                    std_basic_string_view_char__std_char_traits_char__::copy(
                        LvalueRef::bind(name_.as_pointer()),
                        array_field_ptr!(this, _M_name),
                        63 as usize,
                        0_usize,
                    )
                };
            }
        }
    }
    pub fn mib(this: LvalueRef<Const<Self>>) -> std_text_encoding_id {
        let this = this.const_cast();
        return (field!(field!(this, _M_rep).cloned(), _M_id).read()) as std_text_encoding_id;
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return array_field_ptr!(this, _M_name);
    }
    pub fn aliases(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view {
        let this = this.const_cast();
        return if (elem!(field!(field!(this, _M_rep).cloned(), _M_name).cloned(), 0).read()) != 0 {
            {
                let __v: Value<std_text_encoding_aliases_view> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_text_encoding_aliases_view::constructor_1(
                    __v.as_pointer(),
                    field!(this, _M_rep).cloned(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        } else {
            {
                let __v: Value<std_text_encoding_aliases_view> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_text_encoding_aliases_view::constructor_1(
                    __v.as_pointer(),
                    Ptr::<std_text_encoding__Rep>::null(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn literal() -> std_text_encoding {
        return {
            let __v: Value<std_text_encoding> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_text_encoding::constructor_2(__v.as_pointer(), {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"UTF-8"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn environment() -> std_text_encoding {
        return {
            let __v: Value<std_text_encoding> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_text_encoding::constructor_2(__v.as_pointer(), {
                __cpp2rust_environment_encoding_44()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn _M_is_environment(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_12: Value<std_text_encoding > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_12 = Rc::new(RefCell::new({ std_text_encoding::environment() })));
                operator_eq_46(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_12.as_pointer()),
                )
            }
        };
    }
    fn _S_comp(
        mut a_: std_basic_string_view_char__std_char_traits_char__,
        mut b_: std_basic_string_view_char__std_char_traits_char__,
    ) -> bool {
        return { __cpp2rust_same_encoding_43(a_, b_) };
    }
    fn _S_find_name(
        mut name_: std_basic_string_view_char__std_char_traits_char__,
    ) -> Ptr<std_text_encoding__Rep> {
        if {
            operator_eq_30((name_).clone(), {
                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __v.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"UTF-8"),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        } {
            return _S_reps_48
                .with(|v| v.decay())
                .offset((2) as isize)
                .offset((414) as isize);
        }
        let mut first_: Ptr<std_text_encoding__Rep> =
            _S_reps_48.with(|v| v.decay()).offset((2) as isize);
        let mut end_: Ptr<std_text_encoding__Rep> =
            ({ end_0(_S_reps_48.with(|v| v.decay())) }).offset(-((1) as isize));
        {
            let mut r_: Ptr<std_text_encoding__Rep> = (first_).clone();
            'loop_: while { (r_).clone() } != { (end_).clone() } {
                'for_body: {
                    if {
                        std_text_encoding::_S_comp(
                            {
                                let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                    __v.as_pointer(),
                                    field!(r_, _M_name).cloned(),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                            (name_).clone(),
                        )
                    } {
                        let mut id_: i32 = field!(r_, _M_id).read();
                        'loop_: while { field!(elem!(r_, -1_i32), _M_id).read() } == { id_ } {
                            r_.prefix_dec();
                        }
                        return (r_).clone();
                    }
                }
                r_.prefix_inc();
            }
        }
        return _S_reps_48.with(|v| v.decay());
    }
    fn _S_find_id(mut id_: std_text_encoding_id) -> Ptr<std_text_encoding__Rep> {
        let i_: Value<i32> = Rc::new(RefCell::new(id_ as i32));
        let mut r_: Ptr<std_text_encoding__Rep> = {
            lower_bound_51(
                _S_reps_48.with(|v| v.decay()),
                ({ end_0(_S_reps_48.with(|v| v.decay())) }).offset(-((1) as isize)),
                LvalueRef::bind(i_.as_pointer()),
            )
        };
        if { field!(r_, _M_id).read() } == { *i_.borrow() } {
            return (r_).clone();
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            return _S_reps_48.with(|v| v.decay()).offset((1) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std_text_encoding {
    fn default() -> Self {
        {
            std_text_encoding {
                _M_rep: _S_reps_48.with(|v| v.decay()).offset((1) as isize),
                _M_name: Box::<[_]>::from([0_i8; 64]),
            }
        }
    }
}
pub fn operator_add_52(
    i_: std_text_encoding_aliases_view__Iterator,
    mut n_: i32,
) -> std_text_encoding_aliases_view__Iterator {
    let i_: Value<std_text_encoding_aliases_view__Iterator> = Rc::new(RefCell::new(i_));
    std_text_encoding_aliases_view__Iterator::operator_add_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return (*i_.borrow()).clone();
}
pub fn operator_add_53(
    mut n_: i32,
    i_: std_text_encoding_aliases_view__Iterator,
) -> std_text_encoding_aliases_view__Iterator {
    let i_: Value<std_text_encoding_aliases_view__Iterator> = Rc::new(RefCell::new(i_));
    std_text_encoding_aliases_view__Iterator::operator_add_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return (*i_.borrow()).clone();
}
pub fn operator_sub_54(
    i_: std_text_encoding_aliases_view__Iterator,
    mut n_: i32,
) -> std_text_encoding_aliases_view__Iterator {
    let i_: Value<std_text_encoding_aliases_view__Iterator> = Rc::new(RefCell::new(i_));
    std_text_encoding_aliases_view__Iterator::operator_sub_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return (*i_.borrow()).clone();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_text_encoding_aliases_view__Iterator {
    #[offset(0)]
    #[byte_size(8)]
    _M_rep: Ptr<std_text_encoding__Rep>,
    #[offset(8)]
    _M_id: i32,
}
impl std_text_encoding_aliases_view__Iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        if {
            std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
                this.clone(),
            ))
        } {
            return field!(field!(this, _M_rep).cloned(), _M_name).cloned();
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            return Ptr::<i8>::from_string_literal(b"");
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_inc_3(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        if {
            std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
                this.clone(),
            ))
        } {
            field!(this, _M_rep).with_mut(|__v| {
                __v.prefix_inc();
            });
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            MoveAssignable::move_assign(
                ((this).clone()).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    <std_text_encoding_aliases_view__Iterator>::default(),
                )))
                .as_pointer())
                .bind_rvalue(),
            )
            .as_pointer();
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_dec_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        let mut decrementable_: bool = (!((field!(this, _M_rep).cloned()).is_null()))
            && ({ field!(elem!(field!(this, _M_rep).cloned(), -1_i32), _M_id).read() } == {
                field!(this, _M_id).read()
            });
        if decrementable_ {
            field!(this, _M_rep).with_mut(|__v| {
                __v.prefix_dec();
            });
        } else {
            std::hint::cold_path();
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
            MoveAssignable::move_assign(
                ((this).clone()).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    <std_text_encoding_aliases_view__Iterator>::default(),
                )))
                .as_pointer())
                .bind_rvalue(),
            )
            .as_pointer();
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_5(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_text_encoding_aliases_view__Iterator {
        let this = this.as_pointer();
        let mut it_: std_text_encoding_aliases_view__Iterator = (*this.upgrade().deref()).clone();
        std_text_encoding_aliases_view__Iterator::operator_inc_3(LvalueRef::bind((this).clone()));
        return it_;
    }
    pub fn operator_post_dec_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_text_encoding_aliases_view__Iterator {
        let this = this.as_pointer();
        let mut it_: std_text_encoding_aliases_view__Iterator = (*this.upgrade().deref()).clone();
        std_text_encoding_aliases_view__Iterator::operator_dec_4(LvalueRef::bind((this).clone()));
        return it_;
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut n_: i32) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            temporary!(__tmp_13: Value<std_text_encoding_aliases_view__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_text_encoding_aliases_view__Iterator::operator_deref(LvalueRef::bind(
                    temporary!(
                        __tmp_13 = Rc::new(RefCell::new({
                            operator_add_52({ (*this.upgrade().deref()).clone() }, n_)
                        }))
                    ),
                ))
            }
        };
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n_: i32,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        if !((field!(this, _M_rep).cloned()).is_null()) {
            if n_ > 0 {
                if ({ n_ as i64 } < {
                    (({ end_0(_S_reps_48.with(|v| v.decay())) }) - field!(this, _M_rep).cloned())
                        as i64
                }) && ({ field!(elem!(field!(this, _M_rep).cloned(), n_ - 1), _M_id).read() }
                    == { field!(this, _M_id).read() })
                {
                    {
                        let _ptr = field!(this, _M_rep);
                        _ptr.write(_ptr.read() + n_)
                    };
                } else {
                    std::hint::cold_path();
                    {
                        temporary!(__tmp_14: Value<std_text_encoding_aliases_view__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __object = (this).clone();
                            temporary!(
                                __tmp_14 = Rc::new(RefCell::new(
                                    <std_text_encoding_aliases_view__Iterator>::default()
                                ))
                            );
                            std_text_encoding_aliases_view__Iterator::operator_eq_11(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(__tmp_14.as_pointer()),
                            )
                        }
                    };
                }
            } else if n_ < 0 {
                if ({ n_ as i64 } > {
                    (_S_reps_48.with(|v| v.decay()) - field!(this, _M_rep).cloned()) as i64
                }) && ({ field!(elem!(field!(this, _M_rep).cloned(), n_), _M_id).read() } == {
                    field!(this, _M_id).read()
                }) {
                    {
                        let _ptr = field!(this, _M_rep);
                        _ptr.write(_ptr.read() + n_)
                    };
                } else {
                    std::hint::cold_path();
                    {
                        temporary!(__tmp_15: Value<std_text_encoding_aliases_view__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __object = (this).clone();
                            temporary!(
                                __tmp_15 = Rc::new(RefCell::new(
                                    <std_text_encoding_aliases_view__Iterator>::default()
                                ))
                            );
                            std_text_encoding_aliases_view__Iterator::operator_eq_11(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(__tmp_15.as_pointer()),
                            )
                        }
                    };
                }
            }
        }
        if n_ != 0 {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n_: i32,
    ) -> LvalueRef<std_text_encoding_aliases_view__Iterator> {
        let this = this.as_pointer();
        if n_ == (-2147483648 as i32) {
            std::hint::cold_path();
            return LvalueRef::bind(
                ({
                    std_text_encoding_aliases_view__Iterator::operator_add_assign(
                        LvalueRef::bind(this.clone()),
                        2147483647 as i32,
                    )
                })
                .as_pointer(),
            );
        }
        return LvalueRef::bind(
            ({
                std_text_encoding_aliases_view__Iterator::operator_add_assign(
                    LvalueRef::bind(this.clone()),
                    -n_,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_sub(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> i32 {
        let this = this.const_cast();
        let i_ = i_.const_cast();
        if { field!(this, _M_id).read() } == { field!(i_, _M_id).read() } {
            return ((field!(this, _M_rep).cloned() - field!(i_, _M_rep).cloned()) as i64) as i32;
        }
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return 2147483647 as i32;
    }
    pub fn operator_eq_11(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ field!(this, _M_rep).cloned() } == { field!(_a0, _M_rep).cloned() })
            && ({ field!(this, _M_id).read() } == { field!(_a0, _M_id).read() });
    }
    pub fn operator_eq_12(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_text_encoding_aliases_view__Sentinel,
    ) -> bool {
        let this = this.const_cast();
        return !({
            std_text_encoding_aliases_view__Iterator::_M_dereferenceable(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_text_encoding_aliases_view__Iterator>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let i_ = i_.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(field!(this, _M_rep).cloned()),
            &(field!(i_, _M_rep).cloned()),
        ));
    }
    fn constructor_2(this: Ptr<Self>, mut r_: Ptr<std_text_encoding__Rep>) {
        field!(this, _M_rep).write((r_).clone());
        field!(this, _M_id).write(if !(r_).is_null() {
            field!(r_, _M_id).read()
        } else {
            0
        });
    }
    fn _M_dereferenceable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!((field!(this, _M_rep).cloned()).is_null()))
            && ({ field!(field!(this, _M_rep).cloned(), _M_id).read() } == {
                field!(this, _M_id).read()
            });
    }
}
impl IteratorTraits for std_text_encoding_aliases_view__Iterator {
    type DifferenceType = i32;
    type ValueType = Ptr<i8>;
    type Pointer = ();
    type Reference = Ptr<i8>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_text_encoding_aliases_view__Iterator {
    fn default() -> Self {
        {
            std_text_encoding_aliases_view__Iterator {
                _M_rep: Ptr::<std_text_encoding__Rep>::null(),
                _M_id: 0,
            }
        }
    }
}
impl std_text_encoding_aliases_view {
    pub fn begin(this: LvalueRef<Const<Self>>) -> std_text_encoding_aliases_view__Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_text_encoding_aliases_view__Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_text_encoding_aliases_view__Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_begin).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
pub fn advance_by_55(
    it: LvalueRef<Ptr<std_text_encoding__Rep>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_56(it: LvalueRef<Ptr<std_text_encoding__Rep>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_55(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_57(
    mut first: Ptr<std_text_encoding__Rep>,
    mut last: Ptr<std_text_encoding__Rep>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_58(
    mut first: Ptr<std_text_encoding__Rep>,
    mut last: Ptr<std_text_encoding__Rep>,
) -> isize {
    return { distance_between_57(first, last, RandomAccessIteratorTag) };
}
pub fn lower_bound_51(
    mut first: Ptr<std_text_encoding__Rep>,
    mut last: Ptr<std_text_encoding__Rep>,
    value: LvalueRef<Const<i32>>,
) -> Ptr<std_text_encoding__Rep> {
    let value = value.const_cast();
    let mut n: isize = { distance_58((first).clone(), (last).clone()) };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        let middle: Value<Ptr<std_text_encoding__Rep>> = Rc::new(RefCell::new((first).clone()));
        {
            advance_56(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if {
            operator_lt_49(
                LvalueRef::bind({ (*middle.borrow()).clone() }),
                value.read(),
            )
        } {
            (*middle.borrow_mut()).prefix_inc();
            first = (*middle.borrow()).clone();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    return (first).clone();
}
pub fn char_traits_eq_29(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_28(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_copy_27(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) -> Ptr<i8> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return (to).clone();
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std_text_encoding_aliases_view__Iterator {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_text_encoding_aliases_view__Iterator {
    type IndirectionResult = Ptr<i8>;
    fn indirection(a: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_text_encoding_aliases_view__Iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_3(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_text_encoding_aliases_view__Iterator {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_5(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_text_encoding_aliases_view__Iterator {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_text_encoding_aliases_view__Iterator {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
::libcc2rs::foreign_function!(nl_langinfo_l_foreign = nl_langinfo_l(a0: i32 , a1: Ptr< CLocale > , ) -> Ptr< i8 > );
pub fn __cpp2rust_init_globals() {
    let _ = begin_17.with(|_| ());
    let _ = end_18.with(|_| ());
    let _ = size_19.with(|_| ());
    let _ = empty_20.with(|_| ());
    let _ = data_21.with(|_| ());
    let _ = cbegin_22.with(|_| ());
    let _ = cend_23.with(|_| ());
    let _ = advance_24.with(|_| ());
    let _ = prev_25.with(|_| ());
    let _ = npos_26.with(|_| ());
    let _ = max_name_length_45.with(|_| ());
    let _ = _S_reps_48.with(|_| ());
}
