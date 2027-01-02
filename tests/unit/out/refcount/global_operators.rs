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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false__ { type DifferenceType = isize ; type ValueType = (Value<(Value<i32>, Value<i32>)>, Value<i32>) ; type Pointer = Ptr< (Value<(Value<i32>, Value<i32>)>, Value<i32>) > ; type Reference = LvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true__ { type DifferenceType = isize ; type ValueType = (Value<(Value<i32>, Value<i32>)>, Value<i32>) ; type Pointer = Ptr< (Value<(Value<i32>, Value<i32>)>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<(Value<i32>, Value<i32>)>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_pair_int__int__ {}
impl std_less_std_pair_int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
        b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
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
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_int__int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
    args: RvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_int__int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_7(
    __return: Ptr<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_8(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_9(
    a: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_10(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_12(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_14(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_15(
    allocator: LvalueRef<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_16(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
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
pub struct std___cpp2rust_key_of_set_std_pair_int__int__ {}
impl std___cpp2rust_key_of_set_std_pair_int__int__ {
    pub fn key(
        value: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_pair_int__int___int_ {}
impl std___cpp2rust_key_of_map_std_pair_int__int___int_ {
    pub fn key(
        value: LvalueRef<Const<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_5 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_6 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_int__int___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_int__int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<(Value<i32>, Value<i32>)>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            Constructor::construct(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                (((key).clone()).bind_rvalue(),),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(12)]
    pub value: (Value<(Value<i32>, Value<i32>)>, Value<i32>),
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
pub struct std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_int__int__,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_int__int__,
                    __base
                ))
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int__int___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_int__int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<(Value<i32>, Value<i32>)>, Value<i32>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base))) , value)   ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<(Value<i32>, Value<i32>)>, Value<i32>);
    type Pointer = Ptr<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>;
    type Reference = LvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<(Value<i32>, Value<i32>)>, Value<i32>);
    type Pointer = Ptr<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_23(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__int__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_pair_int__int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_8 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__new_77_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__lower_bound_81_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_24 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__new_77_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<(Value<i32>, Value<i32>) >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_18 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_22 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_int__int___true_ =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); { return { temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_1,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__new_77_const_struct_std_pair_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__int__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_pair_int__int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_7 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__lower_bound_81_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_2 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_23 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_2.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__new_77_struct_std_pair_const_struct_std_pair_int__int___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<(Value<i32>, Value<i32>) >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_18 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_22 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ =   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_4,   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__new_77_const_struct_std_pair_const_struct_std_pair_int__int___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_struct_std_pair_int__int___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<(Value<i32>, Value<i32>)>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_std_pair_int__int___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_pair_int__int___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__int__,
}
impl std_map_std_pair_int__int___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ , }
impl std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<(Value<i32>, Value<i32>) >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( *( *temporary!(__tmp_6,   { std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>, Value<bool>) > , key: RvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___::__try_emplace_18_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_struct_std_pair_int__int_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>, Value<bool>) > , key: RvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_7: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_7 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__new_77_struct_std___cpp2rust_mapped_struct_std_pair_int__int_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ , }
impl std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
pub fn operator_lt_25(
    a: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    printf!(b"called\n");
    return { *(*a.upgrade().deref()).0.borrow() } < { *(*b.upgrade().deref()).0.borrow() };
}
pub fn operator_eq_26(
    a: LvalueRef<Const<CxxVector<i32>>>,
    b: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    printf!(b"called ==\n");
    return true;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___::constructor_1());
    {
        let mut i: i32 = 3;
        'loop_: while i > 0 {
            'for_body: {
                {
                    temporary!(__tmp_8: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<(
                            Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_>,
                            Value<bool>,
                        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            temporary!(
                                __tmp_8 = Rc::new(RefCell::new((
                                    Rc::new(RefCell::new(1)),
                                    Rc::new(RefCell::new(i))
                                )))
                            );
                            std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::insert_38 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_8.as_pointer() ) , )
                        };
                    }
                };
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %d\n" ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ) }   ,  *(  * ( { std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ) }   )))) , ) } ) .upgrade().deref()   ).1.borrow()  )
    };
    object!(mut v, CxxVector<(Value<i32>, Value<i32>)>, |v| {
        CxxVector::construct(
            v,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(3))),
                    (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(2))),
                    (Rc::new(RefCell::new(1)), Rc::new(RefCell::new(1))),
                ]))))
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_10 = Rc::new(RefCell::new((v).begin())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_11 = Rc::new(RefCell::new((v).end())))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<(Value<i32>, Value<i32>)> {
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
    printf!(
        b"%d\n",
        *(*(v).element(0_usize).upgrade().deref()).1.borrow()
    );
    {
        temporary!(__tmp_12: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            *(*(libcc2rs::max(
                (temporary!(
                    __tmp_12 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(1))
                    )))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_13 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(2))
                    )))
                ))
                .bind_lvalue_const()
            ))
            .const_cast()
            .upgrade()
            .deref())
            .1
            .borrow()
        )
    };
    {
        temporary!(__tmp_14: Value<std_less_std_pair_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_15 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(1))
                    )))
                );
                temporary!(
                    __tmp_16 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(2))
                    )))
                );
                std_less_std_pair_int__int__::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_14 = Rc::new(RefCell::new(<std_less_std_pair_int__int__>::default()))
                    )),
                    LvalueRef::bind(__tmp_15.as_pointer()),
                    LvalueRef::bind(__tmp_16.as_pointer()),
                )
            }) as i32
        )
    };
    object!(m, std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___::constructor_1());
    {
        temporary!(__tmp_17: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_17 = Rc::new(RefCell::new((Rc::new(RefCell::new( 1  )), Rc::new(RefCell::new( 1  ))) ))); std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ :: operator_index_5 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , ) }   ).as_pointer() .write( 1 )
    };
    {
        temporary!(__tmp_18: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_18 = Rc::new(RefCell::new((Rc::new(RefCell::new( 1  )), Rc::new(RefCell::new( 2  ))) ))); std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ :: operator_index_5 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_18.as_pointer() ) , ) }   ).as_pointer() .write( 2 )
    };
    printf!(b"%zu\n", {
        std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
    });
    object!(mut w, CxxVector<CxxVector<i32>>, |w| {
        temporary!(__tmp_19: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            w,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_19, {
                    CxxVector::construct(
                        __tmp_19.as_pointer().decay().offset(0),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay(),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    CxxVector::construct(
                        __tmp_19.as_pointer().decay().offset(1),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([2])))).decay(),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (match (
                temporary!(
                    __tmp_21,
                    match (
                        temporary!(__tmp_23 = Rc::new(RefCell::new((w).begin()))),
                        temporary!(__tmp_25 = Rc::new(RefCell::new((w).end()))),
                        temporary!(
                            __tmp_27,
                            CxxVector::construct(
                                __tmp_27.as_pointer(),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (Rc::new(RefCell::new(Box::<[_]>::from([2,])))).decay(),
                                    1
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),)
                            )
                        ),
                    ) {
                        (__tmp_22, __tmp_24, __tmp_26) => {
                            {
                                let __it = ((__tmp_22).clone()).bind_parameter_object();
                                let __last = ((__tmp_24).clone()).bind_parameter_object();
                                let __value = <CxxVector<i32>>::reference_from(
                                    ((__tmp_26).clone()).bind_lvalue_const(),
                                );
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    __value.clone(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    __tmp_21.as_pointer(),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ),
                temporary!(__tmp_29 = Rc::new(RefCell::new((w).begin()))),
            ) {
                (__tmp_20, __tmp_28) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_20).clone()).bind_lvalue_const(),
                            ((__tmp_28).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_30: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_30 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(1))
                    )))
                );
                temporary!(
                    __tmp_31 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(2))
                    )))
                );
                operator_lt_25(
                    LvalueRef::bind(__tmp_30.as_pointer()),
                    LvalueRef::bind(__tmp_31.as_pointer()),
                )
            }) as i32
        )
    };
    0
}
pub fn allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<i32>, Value<i32>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<i32>, Value<i32>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_29(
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
pub fn allocator_max_size_30(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_31(
    _a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_32(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut object: Ptr<(Value<i32>, Value<i32>)>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_34(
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
pub fn allocator_construct_35(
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
pub fn allocator_construct_36(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut object: Ptr<(Value<i32>, Value<i32>)>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_37(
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
pub fn allocator_construct_38(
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
pub fn allocator_destroy_39(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_40(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut object: Ptr<(Value<i32>, Value<i32>)>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_41(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    type IndirectionResult = LvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>)>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<(Value<i32>, Value<i32>)>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
