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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_:
        std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false__ { type DifferenceType = isize ; type ValueType = (Value<table29_member_operator_Version>, Value<i32>) ; type Pointer = Ptr< (Value<table29_member_operator_Version>, Value<i32>) > ; type Reference = LvalueRef<(Value<table29_member_operator_Version>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true__ { type DifferenceType = isize ; type ValueType = (Value<table29_member_operator_Version>, Value<i32>) ; type Pointer = Ptr< (Value<table29_member_operator_Version>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<table29_member_operator_Version>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_table29_member_operator_Version_ {}
impl std_less_table29_member_operator_Version_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<table29_member_operator_Version>>,
        b: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({
            table29_member_operator_Version::operator_lt(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        });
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<table29_member_operator_Version>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, LvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<table29_member_operator_Version>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
    args: RvalueRef<(Value<table29_member_operator_Version>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>>,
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
pub struct std___cpp2rust_key_of_map_table29_member_operator_Version__int_ {}
impl std___cpp2rust_key_of_map_table29_member_operator_Version__int_ {
    pub fn key(
        value: LvalueRef<Const<(Value<table29_member_operator_Version>, Value<i32>)>>,
    ) -> LvalueRef<Const<table29_member_operator_Version>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_:
        Ptr<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) } ) ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___std_allocator_std_pair_const_table29_member_operator_Version__int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<table29_member_operator_Version>, Value<i32>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(Value<table29_member_operator_Version>, Value<i32>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<table29_member_operator_Version>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write((*key.upgrade().deref()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(12)]
    pub value: (Value<table29_member_operator_Version>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base)))
    }
}
pub fn __cpp2rust_tree_next_9(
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
    'loop_: while ({ (link).clone() } == { field!(parent, right).cloned() }) {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if ({ field!(link, right).cloned() } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_10(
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
    'loop_: while ({ (link).clone() } == { field!(parent, left).cloned() }) {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return (parent).clone();
}
pub fn __cpp2rust_tree_replace_11(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { field!(parent, left).cloned() }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_12(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_11((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_13(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_11((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_14(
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
        if ({ (parent).clone() } == { field!(header, left).cloned() }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { field!(header, right).cloned() }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool =
            ({ (parent).clone() } == { field!(grandparent, left).cloned() });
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
            if ({ (link).clone() } == { field!(parent, right).cloned() }) {
                ({ __cpp2rust_tree_rotate_left_12((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_13((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { field!(parent, left).cloned() }) {
                ({ __cpp2rust_tree_rotate_right_13((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_12((header).clone(), (grandparent).clone()) });
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<table29_member_operator_Version>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<table29_member_operator_Version>, Value<i32>)> {
        let this = this.const_cast();
        return ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_,
    > {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_9(field!(this, __link_).cloned()) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
    {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_9(field!(this, __link_).cloned()) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<table29_member_operator_Version>, Value<i32>);
    type Pointer = Ptr<(Value<table29_member_operator_Version>, Value<i32>)>;
    type Reference = LvalueRef<(Value<table29_member_operator_Version>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ >>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<table29_member_operator_Version>, Value<i32>);
    type Pointer = Ptr<(Value<table29_member_operator_Version>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<table29_member_operator_Version>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, __link_).cloned() } == { field!(b, __link_).cloned() });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_table29_member_operator_Version_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<table29_member_operator_Version>, Value<i32>)>,
}
impl std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_table29_member_operator_Version_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) } ) ;
( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__lower_bound_79_struct_table29_member_operator_Version ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__new_75_struct_std_pair_const_struct_table29_member_operator_Version__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<table29_member_operator_Version >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_table29_member_operator_Version__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }) { return (parent ).clone() ;
} previous = ( { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { field!(this , header_).cloned()  }) ) || ( ( { std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_table29_member_operator_Version__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_14 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_table29_member_operator_Version__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ = ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_table29_member_operator_Version__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__new_75_const_struct_std_pair_const_struct_table29_member_operator_Version__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return (top ).clone() ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( field!(other, size_).read() == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) } ) ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_struct_table29_member_operator_Version_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<table29_member_operator_Version >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_struct_table29_member_operator_Version__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<table29_member_operator_Version>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_struct_table29_member_operator_Version__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<table29_member_operator_Version>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_struct_table29_member_operator_Version ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return (bound ).clone() ;
} }
impl Destructible for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) } ) ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_table29_member_operator_Version__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_table29_member_operator_Version_,
}
impl std_map_table29_member_operator_Version__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ , }
impl Upcast<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_> for std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ {  fn upcast(__p: Ptr< std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ > ) -> Ptr< std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___> for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_ > ) -> Ptr< std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___>(offset_of_field!(std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___, __base))) } }
impl std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_>, Value<bool>) > , key: LvalueRef<Const<table29_member_operator_Version >>, ) { let this = this.as_pointer(); let key = key.const_cast(); ( { std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___::__try_emplace_12_const_struct_table29_member_operator_Version_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_const_struct_table29_member_operator_Version_ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_>, Value<bool>) > , key: LvalueRef<Const<table29_member_operator_Version >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::__new_75_struct_std___cpp2rust_mapped_const_struct_table29_member_operator_Version_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table28_equal_operator_Ticket {
    #[offset(0)]
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ field!(this, number).read() } == { field!(other, number).read() });
    }
}
pub fn test_16() {
    object!(
        mut tickets,
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| CxxVector::construct(
            (tickets),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ]))))
                .decay()),
                5
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                Indirection::indirection(
                    (temporary!(
                        __tmp_6,
                        ({
                            temporary!(
                                __tmp_9 = Rc::new(RefCell::new(table28_equal_operator_Ticket {
                                    number: 7,
                                }))
                            );
                            {
                                let __it = (temporary!(
                                    __tmp_7 = Rc::new(RefCell::new((tickets).begin()))
                                ))
                                .bind_parameter_object();
                                let __last =
                                    (temporary!(__tmp_8 = Rc::new(RefCell::new((tickets).end()))))
                                        .bind_parameter_object();
                                let __value = <table28_equal_operator_Ticket>::reference_from(
                                    (__tmp_9.as_pointer()).bind_lvalue_const(),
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
                                    (__tmp_6.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        })
                    ))
                    .bind_lvalue_const()
                )
                .as_pointer(),
                number
            )
            .read()
                == 7)
        )
    };
    {
        temporary!(__tmp_11: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_10,
                    ({
                        temporary!(
                            __tmp_13 =
                                Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 5 }))
                        );
                        {
                            let __it =
                                (temporary!(__tmp_11 = Rc::new(RefCell::new((tickets).begin()))))
                                    .bind_parameter_object();
                            let __last =
                                (temporary!(__tmp_12 = Rc::new(RefCell::new((tickets).end()))))
                                    .bind_parameter_object();
                            let __value = <table28_equal_operator_Ticket>::reference_from(
                                (__tmp_13.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_10.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }
                    })
                ))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
    object!(
        last,
        (RandomAccessIterator<table28_equal_operator_Ticket>),
        |last| {
            temporary!(__tmp_14: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __it = (temporary!(__tmp_14 = Rc::new(RefCell::new((tickets).begin()))))
                    .bind_parameter_object();
                let __last = (temporary!(__tmp_15 = Rc::new(RefCell::new((tickets).end()))))
                    .bind_parameter_object();
                if Cpp17EqualityComparable::is_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    Constructor::construct((last.clone()), (__last.as_pointer().bind_rvalue(),));
                } else {
                    object!(
                        __write,
                        RandomAccessIterator<table28_equal_operator_Ticket>,
                        |__this| Constructor::construct(
                            __this,
                            (__it.as_pointer().bind_lvalue_const(),)
                        )
                    );
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        if !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        ) {
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            <table28_equal_operator_Ticket as AssignableFrom<_>>::assign_from(
                                Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            );
                        }
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                    Constructor::construct((last.clone()), (__write.as_pointer().bind_rvalue(),));
                }
            }
        }
    );
    assert!(
        ((field!((tickets).element((0_usize)), number).read() == 4)
            && (field!((tickets).element((1_usize)), number).read() == 7)
            && (field!((tickets).element((2_usize)), number).read() == 9))
    );
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (NotEqualComparable::is_not_equal(
            (last.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (last.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table28_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table28_result_convertible_to_bool_Ticket {
    #[offset(0)]
    pub number: i32,
}
impl table28_result_convertible_to_bool_Ticket {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = this.const_cast();
        let other = other.const_cast();
        return table28_result_convertible_to_bool_Truth {
            value: ({ field!(this, number).read() } == { field!(other, number).read() }),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table28_result_convertible_to_bool_Badge {
    #[offset(0)]
    pub id: i32,
}
impl table28_result_convertible_to_bool_Badge {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<i32>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = this.const_cast();
        let other = other.const_cast();
        return table28_result_convertible_to_bool_Truth {
            value: ({ field!(this, id).read() } == { (other.read()) }),
        };
    }
}
pub fn test_17() {
    object!(
        mut tickets,
        (CxxVector<table28_result_convertible_to_bool_Ticket>),
        |tickets| CxxVector::construct(
            (tickets),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                Indirection::indirection(
                    (temporary!(
                        __tmp_16,
                        ({
                            temporary!(
                                __tmp_19 = Rc::new(RefCell::new(
                                    table28_result_convertible_to_bool_Ticket { number: 9 }
                                ))
                            );
                            {
                                let __it = (temporary!(
                                    __tmp_17 = Rc::new(RefCell::new((tickets).begin()))
                                ))
                                .bind_parameter_object();
                                let __last =
                                    (temporary!(__tmp_18 = Rc::new(RefCell::new((tickets).end()))))
                                        .bind_parameter_object();
                                let __value =
                                    <table28_result_convertible_to_bool_Ticket>::reference_from(
                                        (__tmp_19.as_pointer()).bind_lvalue_const(),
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
                                    (__tmp_16.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        })
                    ))
                    .bind_lvalue_const()
                )
                .as_pointer(),
                number
            )
            .read()
                == 9)
        )
    };
    {
        temporary!(__tmp_21: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_20,
                    ({
                        temporary!(
                            __tmp_23 =
                                Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                                    number: 5,
                                }))
                        );
                        {
                            let __it =
                                (temporary!(__tmp_21 = Rc::new(RefCell::new((tickets).begin()))))
                                    .bind_parameter_object();
                            let __last =
                                (temporary!(__tmp_22 = Rc::new(RefCell::new((tickets).end()))))
                                    .bind_parameter_object();
                            let __value =
                                <table28_result_convertible_to_bool_Ticket>::reference_from(
                                    (__tmp_23.as_pointer()).bind_lvalue_const(),
                                );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_20.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }
                    })
                ))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
    object!(
        mut badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| CxxVector::construct(
            (badges),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_25: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                Indirection::indirection(
                    (temporary!(
                        __tmp_24,
                        ({
                            temporary!(__tmp_25 = Rc::new(RefCell::new((badges).begin())));
                            temporary!(__tmp_26 = Rc::new(RefCell::new((badges).end())));
                            temporary!(__tmp_27 = Rc::new(RefCell::new(2)));
                            find_18(
                                __tmp_24.as_pointer(),
                                ParameterObject::bind(__tmp_25.as_pointer()),
                                ParameterObject::bind(__tmp_26.as_pointer()),
                                LvalueRef::bind(__tmp_27.as_pointer()),
                            )
                        })
                    ))
                    .bind_lvalue_const()
                )
                .as_pointer(),
                id
            )
            .read()
                == 2)
        )
    };
    {
        temporary!(__tmp_29: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_28,
                    ({
                        temporary!(__tmp_29 = Rc::new(RefCell::new((badges).begin())));
                        temporary!(__tmp_30 = Rc::new(RefCell::new((badges).end())));
                        temporary!(__tmp_31 = Rc::new(RefCell::new(8)));
                        find_18(
                            __tmp_28.as_pointer(),
                            ParameterObject::bind(__tmp_29.as_pointer()),
                            ParameterObject::bind(__tmp_30.as_pointer()),
                            LvalueRef::bind(__tmp_31.as_pointer()),
                        )
                    })
                ))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((badges).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
}
libcc2rs::shared_static!(
    pub static less_calls_19: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct table29_member_operator_Version {
    #[offset(0)]
    pub major: i32,
    #[offset(4)]
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        (*less_calls_19.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ field!(this, major).read() } < { field!(other, major).read() })
            || (({ field!(this, major).read() } == { field!(other, major).read() })
                && ({ field!(this, minor).read() } < { field!(other, minor).read() }));
    }
}
pub fn test_20() {
    let old_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 1,
            minor: 4,
        }));
    let new_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 2,
            minor: 0,
        }));
    assert!(
        (field!(
            (libcc2rs::max(
                (old_version.as_pointer()).bind_lvalue_const(),
                (new_version.as_pointer()).bind_lvalue_const()
            ))
            .const_cast(),
            major
        )
        .read()
            == 2)
    );
    assert!(
        (field!(
            (libcc2rs::min(
                (old_version.as_pointer()).bind_lvalue_const(),
                (new_version.as_pointer()).bind_lvalue_const()
            ))
            .const_cast(),
            major
        )
        .read()
            == 1)
    );
    assert!((less_calls_19.with(|rc| *rc.borrow()) == 2));
    object!(
        mut versions,
        (CxxVector<table29_member_operator_Version>),
        |versions| CxxVector::construct(
            (versions),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_32 = Rc::new(RefCell::new((versions).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_33 = Rc::new(RefCell::new((versions).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<table29_member_operator_Version> {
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
    assert!(
        ((field!((versions).element((0_usize)), major).read() == 1)
            && (field!((versions).element((0_usize)), minor).read() == 9))
    );
    assert!(
        ((field!((versions).element((1_usize)), major).read() == 2)
            && (field!((versions).element((1_usize)), minor).read() == 0))
    );
    assert!(
        ((field!((versions).element((2_usize)), major).read() == 2)
            && (field!((versions).element((2_usize)), minor).read() == 1))
    );
    {
        temporary!(__tmp_35: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                Indirection::indirection(
                    (temporary!(__tmp_34, {
                        let __it =
                            (temporary!(__tmp_35 = Rc::new(RefCell::new((versions).begin()))))
                                .bind_parameter_object();
                        let __last =
                            (temporary!(__tmp_36 = Rc::new(RefCell::new((versions).end()))))
                                .bind_parameter_object();
                        object!(
                            __best,
                            RandomAccessIterator<table29_member_operator_Version>,
                            |__this| Constructor::construct(
                                __this,
                                (__it.as_pointer().bind_lvalue_const(),)
                            )
                        );
                        if NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        __best.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        __best.as_pointer().bind_lvalue(),
                                        __it.as_pointer().bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                        }
                        Constructor::construct(
                            (__tmp_34.as_pointer()),
                            (__best.as_pointer().bind_rvalue(),),
                        );
                    }))
                    .bind_lvalue_const()
                )
                .as_pointer(),
                minor
            )
            .read()
                == 1)
        )
    };
    object!(downloads, std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___::constructor_1());
    (( { std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(downloads .as_pointer() ) , LvalueRef ::bind ( new_version .as_pointer() ) , ) } ) ).as_pointer() .write( 7 ) ;
    (( { std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(downloads .as_pointer() ) , LvalueRef ::bind ( old_version .as_pointer() ) , ) } ) ).as_pointer() .write( 3 ) ;
    {
        (( { std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(downloads .as_pointer() ) , LvalueRef ::bind ( new_version .as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + 1 )
    };
    assert!(
        (({
            std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::size ( LvalueRef::bind(field_ptr!(downloads .as_pointer() , __base) ) , )
        }) == 2_usize)
    );
    {
        temporary!(__tmp_37: Value<std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(( { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(downloads .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow()) == 3 ) ))
    };
    assert!((( ((( { std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(downloads .as_pointer() ) , LvalueRef ::bind ( new_version .as_pointer() ) , ) } ) ).as_pointer().read()) == 8 ) ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Weight {
    #[offset(0)]
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        mut other: table29_other_operator_shapes_Weight,
    ) -> bool {
        let this = this.const_cast();
        return (field!(this, grams).read() < other.grams);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Height {
    #[offset(0)]
    pub millimeters: i32,
}
pub fn operator_lt_21(
    lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
) -> bool {
    let lhs = lhs.const_cast();
    let rhs = rhs.const_cast();
    return ({ field!(lhs, millimeters).read() } < { field!(rhs, millimeters).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Depth {
    #[offset(0)]
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(field!(this, millimeters).read()),
            &(field!(other, millimeters).read()),
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Length {
    #[offset(0)]
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &(field!(this, meters).read()),
                    &(field!(_a0, meters).read()),
                )),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ field!(this, meters).read() } == { field!(_a0, meters).read() });
    }
}
pub fn test_22() {
    {
        temporary!(__tmp_38: Value<table29_other_operator_shapes_Weight > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<table29_other_operator_shapes_Weight > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                (libcc2rs::max(
                    (temporary!(
                        __tmp_38 = Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                            grams: 3,
                        }))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_39 = Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                            grams: 5,
                        }))
                    ))
                    .bind_lvalue_const()
                ))
                .const_cast(),
                grams
            )
            .read()
                == 5)
        )
    };
    {
        temporary!(__tmp_40: Value<table29_other_operator_shapes_Height > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<table29_other_operator_shapes_Height > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                (libcc2rs::min(
                    (temporary!(
                        __tmp_40 = Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                            millimeters: 30,
                        }))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_41 = Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                            millimeters: 50,
                        }))
                    ))
                    .bind_lvalue_const()
                ))
                .const_cast(),
                millimeters
            )
            .read()
                == 30)
        )
    };
    {
        temporary!(__tmp_42: Value<table29_other_operator_shapes_Depth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<table29_other_operator_shapes_Depth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                (libcc2rs::max(
                    (temporary!(
                        __tmp_42 = Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                            millimeters: 7,
                        }))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_43 = Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                            millimeters: 4,
                        }))
                    ))
                    .bind_lvalue_const()
                ))
                .const_cast(),
                millimeters
            )
            .read()
                == 7)
        )
    };
    {
        temporary!(__tmp_44: Value<table29_other_operator_shapes_Length > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<table29_other_operator_shapes_Length > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                (libcc2rs::min(
                    (temporary!(
                        __tmp_44 = Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                            meters: 2,
                        }))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_45 = Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                            meters: 9,
                        }))
                    ))
                    .bind_lvalue_const()
                ))
                .const_cast(),
                meters
            )
            .read()
                == 2)
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table29_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_result_convertible_to_bool_Priority {
    #[offset(0)]
    pub level: i32,
}
impl table29_result_convertible_to_bool_Priority {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> table29_result_convertible_to_bool_Truth {
        let this = this.const_cast();
        let other = other.const_cast();
        return table29_result_convertible_to_bool_Truth {
            value: ({ field!(this, level).read() } < { field!(other, level).read() }),
        };
    }
}
pub fn test_23() {
    {
        temporary!(__tmp_46: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                (libcc2rs::max(
                    (temporary!(
                        __tmp_46 =
                            Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                                level: 2,
                            }))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_47 =
                            Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                                level: 6,
                            }))
                    ))
                    .bind_lvalue_const()
                ))
                .const_cast(),
                level
            )
            .read()
                == 6)
        )
    };
    {
        temporary!(__tmp_48: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                (libcc2rs::min(
                    (temporary!(
                        __tmp_48 =
                            Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                                level: 2,
                            }))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_49 =
                            Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                                level: 6,
                            }))
                    ))
                    .bind_lvalue_const()
                ))
                .const_cast(),
                level
            )
            .read()
                == 2)
        )
    };
    object!(
        mut priorities,
        (CxxVector<table29_result_convertible_to_bool_Priority>),
        |priorities| CxxVector::construct(
            (priorities),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_50: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_50 = Rc::new(RefCell::new((priorities).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_51 = Rc::new(RefCell::new((priorities).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<table29_result_convertible_to_bool_Priority> {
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
    assert!((field!((priorities).element((0_usize)), level).read() == 1));
    assert!((field!((priorities).element((1_usize)), level).read() == 3));
    assert!((field!((priorities).element((2_usize)), level).read() == 5));
    {
        temporary!(__tmp_53: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                Indirection::indirection(
                    (temporary!(__tmp_52, {
                        let __it =
                            (temporary!(__tmp_53 = Rc::new(RefCell::new((priorities).begin()))))
                                .bind_parameter_object();
                        let __last =
                            (temporary!(__tmp_54 = Rc::new(RefCell::new((priorities).end()))))
                                .bind_parameter_object();
                        object!(
                            __best,
                            RandomAccessIterator<table29_result_convertible_to_bool_Priority>,
                            |__this| Constructor::construct(
                                __this,
                                (__it.as_pointer().bind_lvalue_const(),)
                            )
                        );
                        if NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        __best.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        __best.as_pointer().bind_lvalue(),
                                        __it.as_pointer().bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                        }
                        Constructor::construct(
                            (__tmp_52.as_pointer()),
                            (__best.as_pointer().bind_rvalue(),),
                        );
                    }))
                    .bind_lvalue_const()
                )
                .as_pointer(),
                level
            )
            .read()
                == 5)
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    #[offset(0)]
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ field!(this, value).read() } < { field!(other, value).read() });
    }
}
pub fn test_24() {
    let low: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 1 }),
            )),
            Rc::new(RefCell::new((9))),
        )));
    let high: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new((0))),
        )));
    let high_later: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new((5))),
        )));
    assert!(
        (LessThanComparable::is_less(
            (low.as_pointer()).bind_lvalue_const(),
            (high.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (high_later.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (low.as_pointer()).bind_lvalue_const(),
            (high_later.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (low.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (high_later.as_pointer()).bind_lvalue_const(),
            (high.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (low.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        ({
            ((*(*(libcc2rs::max(
                (low.as_pointer()).bind_lvalue_const(),
                (high.as_pointer()).bind_lvalue_const(),
            ))
            .const_cast()
            .upgrade()
            .deref())
            .1
            .borrow())
                == 0)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_16() });
    ({ test_17() });
    ({ test_20() });
    ({ test_22() });
    ({ test_23() });
    ({ test_24() });
    return 0;
}
pub fn find_18(
    __return: Ptr<RandomAccessIterator<table28_result_convertible_to_bool_Badge>>,
    first: ParameterObject<RandomAccessIterator<table28_result_convertible_to_bool_Badge>>,
    last: ParameterObject<RandomAccessIterator<table28_result_convertible_to_bool_Badge>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while {
        temporary!(__tmp_55: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )) && (!({
            table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind(temporary!(
                __tmp_55 = Rc::new(RefCell::new(
                    ({
                        table28_result_convertible_to_bool_Badge::operator_eq(
                            LvalueRef::bind(
                                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                    .as_pointer(),
                            ),
                            LvalueRef::bind((value).clone()),
                        )
                    })
                ))
            )))
        }))
    } {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>> for table28_equal_operator_Ticket {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind(
            ({
                lhs.write(rhs.read());
                lhs
            })
            .clone(),
        )
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_result_convertible_to_bool_Ticket
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<table28_result_convertible_to_bool_Truth>,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_member_operator_Version
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_member_operator_Version
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Weight
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(({ Self::operator_lt(LvalueRef::bind((a).clone()), b.read()) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Height
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_lt_21(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Depth
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Length
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    fn less(
        __return: Ptr<table29_result_convertible_to_bool_Truth>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    fn less(
        __return: Ptr<table29_result_convertible_to_bool_Truth>,
        a: LvalueRef<Self>,
        b: LvalueRef<Self>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for pairs_spec_p3_members_order_pairs_Rank
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    type IndirectionResult = LvalueRef<(Value<table29_member_operator_Version>, Value<i32>)>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<table29_member_operator_Version>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_member_operator_Version {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for table29_member_operator_Version {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl ConvertibleTo<bool> for table28_result_convertible_to_bool_Truth {
    fn convert(__return: Ptr<bool>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_bool(LvalueRef::bind((from).clone())) }));
    }
}
impl ConvertibleTo<bool> for table29_result_convertible_to_bool_Truth {
    fn convert(__return: Ptr<bool>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_bool(LvalueRef::bind((from).clone())) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_member_operator_Version {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_equal_operator_Ticket {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Ticket {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Badge {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_result_convertible_to_bool_Priority {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_equal_operator_Ticket {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Ticket {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Badge {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_result_convertible_to_bool_Priority {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = less_calls_19.with(|_| ());
}
