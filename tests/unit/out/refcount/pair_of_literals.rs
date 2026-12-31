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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Ptr< i8 >>) ; type Pointer = Ptr< (Value<i32>, Value<Ptr< i8 >>) > ; type Reference = LvalueRef<(Value<i32>, Value<Ptr< i8 >>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Ptr< i8 >>) ; type Pointer = Ptr< (Value<i32>, Value<Ptr< i8 >>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<Ptr< i8 >>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
        return ({ (a.read()) } < { (b.read()) });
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Ptr<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Ptr<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: Ptr<i8>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__::constructor_2_3(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
                (args_3).clone(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>>,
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
pub struct std___cpp2rust_key_of_map_int__const_char_ptr_ {}
impl std___cpp2rust_key_of_map_int__const_char_ptr_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Ptr<i8>>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Ptr< i8 >>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Ptr< i8 >>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Ptr< i8 >>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr____std_pair_const_int__const_char_ptr___std_allocator_std_pair_const_int__const_char_ptr___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Ptr<i8>>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Ptr<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: Ptr<i8>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args).clone());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<i32>, Value<Ptr<i8>>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__,
                    __base
                ),
            )
        })
    }
}
pub fn __cpp2rust_tree_next_9(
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
pub fn __cpp2rust_tree_previous_10(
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
pub fn __cpp2rust_tree_replace_11(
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
pub fn __cpp2rust_tree_rotate_left_12(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_11((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_13(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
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
                ({ __cpp2rust_tree_rotate_left_12((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_13((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_13((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_12((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Ptr<i8>>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<i8>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<i8>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Ptr<i8>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<i8>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<i8>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Ptr<i8>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<Ptr< i8 >>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::insert_42_const_struct_std_pair_const_int__const_char_ptr__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<Ptr< i8 >>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_75_struct_std_pair_const_int__const_char_ptr_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_75_struct_std_pair_const_int__const_char_ptr_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_14 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__const_char_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_75_const_struct_std_pair_const_int__const_char_ptr__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_int__const_char_ptr__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<Ptr< i8 >>) > , mut last : Ptr< (Value<i32>, Value<Ptr< i8 >>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_75_const_struct_std_pair_const_int__const_char_ptr__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_int__const_char_ptr__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Ptr< i8 >>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__const_char_ptr_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Ptr< i8 >>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__const_char_ptr__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__const_char_ptr__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__const_char_ptr__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_> for std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ {  fn upcast(__p: Ptr< std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___> for std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_ > ) -> Ptr< std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___>(offset_of_field!(std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___, __base))) } }
impl
    std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___
{
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<Ptr<i8>>)>>,
    ) {
        let __a0 = __a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
    }
    pub fn emplace_7_int_const_char__ref_arr4arr_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: Ptr<i8>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___::__try_emplace_12_int_const_char__ref_arr4arr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , (value ).clone() , )
        });
        return;
    }
    fn __try_emplace_12_int_const_char__ref_arr4arr(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: Ptr<i8>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_4: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_4 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::__new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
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
pub fn y_16(p: ParameterObject<(Value<i32>, Value<Ptr<i8>>)>) {
    let p = p.as_pointer();
    printf!(
        b"%d %s\n",
        (*(*p.upgrade().deref()).0.borrow()),
        (*(*p.upgrade().deref()).1.borrow()).clone()
    );
}
pub fn z_17(p: LvalueRef<Const<(Value<i32>, Value<Ptr<i8>>)>>) {
    let p = p.const_cast();
    printf!(
        b"%d %s\n",
        (*(*p.upgrade().deref()).0.borrow()),
        (*(*p.upgrade().deref()).1.borrow()).clone()
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl S {
    pub fn m(this: LvalueRef<Self>, p: ParameterObject<(Value<i32>, Value<Ptr<i8>>)>) {
        let p = p.as_pointer();
        let this = this.as_pointer();
        {
            temporary!(__tmp_5: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_5,
                    Constructor::construct(
                        (__tmp_5.as_pointer()),
                        (((p).clone()).bind_lvalue_const(),)
                    )
                );
                y_16(ParameterObject::bind(__tmp_5.as_pointer()))
            })
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(1));
    let mut q: Ptr<i8> = Ptr::<i8>::from_string_literal(b"q");
    {
        temporary!(__tmp_6: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(({ (*n.borrow()) }))),
                    Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"t"))))
                )))
            );
            y_16(ParameterObject::bind(__tmp_6.as_pointer()))
        })
    };
    {
        temporary!(__tmp_7: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((2))),
                    Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"u"))))
                )))
            );
            y_16(ParameterObject::bind(__tmp_7.as_pointer()))
        })
    };
    {
        temporary!(__tmp_8: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((2))),
                    Rc::new(RefCell::new(((q).clone())))
                )))
            );
            y_16(ParameterObject::bind(__tmp_8.as_pointer()))
        })
    };
    {
        temporary!(__tmp_9: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(({ (*n.borrow()) }))),
                    Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"v"))))
                )))
            );
            z_17(LvalueRef::bind(__tmp_9.as_pointer()))
        })
    };
    let s: Value<S> = Rc::new(RefCell::new(S {
        n: Ptr::<i8>::from_string_literal(b"n"),
    }));
    {
        temporary!(__tmp_10: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_10 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(({ (*n.borrow()) }))),
                    Rc::new(RefCell::new(({ (*s.borrow()).n.clone() })))
                )))
            );
            S::m(
                LvalueRef::bind(s.as_pointer()),
                ParameterObject::bind(__tmp_10.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_11: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_11 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(({ (*n.borrow()) }))),
                    Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"lit"))))
                )))
            );
            S::m(
                LvalueRef::bind(s.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
            )
        })
    };
    let a: Value<(Value<i32>, Value<Ptr<i8>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ (*n.borrow()) }))),
        Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"w")))),
    )));
    let b: Value<(Value<i32>, Value<Ptr<i8>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ (*n.borrow()) }))),
        Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"xx")))),
    )));
    MoveAssignable::move_assign(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new((
            Rc::new(RefCell::new((3))),
            Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"yy")))),
        ))))
        .as_pointer())
        .bind_rvalue(),
    )
    .as_pointer();
    {
        temporary!(__tmp_12: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_12,
                Constructor::construct(
                    (__tmp_12.as_pointer()),
                    ((a.as_pointer()).bind_lvalue_const(),)
                )
            );
            y_16(ParameterObject::bind(__tmp_12.as_pointer()))
        })
    };
    {
        temporary!(__tmp_13: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_13,
                Constructor::construct(
                    (__tmp_13.as_pointer()),
                    ((b.as_pointer()).bind_lvalue_const(),)
                )
            );
            y_16(ParameterObject::bind(__tmp_13.as_pointer()))
        })
    };
    {
        temporary!(__tmp_14: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_14 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(({ (*n.borrow()) }))),
                    Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"ctor"))))
                )))
            );
            y_16(ParameterObject::bind(__tmp_14.as_pointer()))
        })
    };
    {
        temporary!(__tmp_15: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_15,
                ({
                    make_pair_18(
                        __tmp_15.as_pointer(),
                        LvalueRef::bind(n.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"made"),
                    )
                })
            );
            y_16(ParameterObject::bind(__tmp_15.as_pointer()))
        })
    };
    object!(mut v, (CxxVector<(Value<i32>, Value<Ptr<i8>>)>), |v| {
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    (
                        Rc::new(RefCell::new(({ (*n.borrow()) }))),
                        Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"a")))),
                    ),
                    (
                        Rc::new(RefCell::new((2))),
                        Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"bc")))),
                    ),
                ]))))
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    CxxVector::push_back(
        (&mut v),
        ((Rc::new(RefCell::new((
            Rc::new(RefCell::new(({ (*n.borrow()) }))),
            Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"pb")))),
        ))))
        .as_pointer())
        .bind_rvalue(),
    );
    CxxVector::emplace_back(
        (&mut v),
        (
            <LvalueRef<i32>>::bind(n.as_pointer()),
            Ptr::<i8>::from_string_literal(b"eb"),
        ),
    );
    {
        let __begin1: Value<RandomAccessIterator<(Value<i32>, Value<Ptr<i8>>)>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<(Value<i32>, Value<Ptr<i8>>)>> =
            Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<(Value<i32>, Value<Ptr<i8>>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                temporary!(__tmp_16: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_16,
                        Constructor::construct(
                            (__tmp_16.as_pointer()),
                            (((e).clone()).bind_lvalue_const(),)
                        )
                    );
                    y_16(ParameterObject::bind(__tmp_16.as_pointer()))
                })
            };
        }
    }
    object!(m, (std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___ ), |m| { temporary!(__tmp_18: Value<Box<[ (Value<i32>, Value<Ptr< i8 >>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_17: Value<CxxInitializerList<(Value<i32>, Value<Ptr< i8 >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_18 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({ (*n.borrow())  }))), Rc::new(RefCell::new((Ptr::<i8 >::from_string_literal(b"m" ) )))) , ] ) ))).decay() ), 1) )))) )  });
    {
        temporary!(__tmp_19: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_19 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((2))),
                        Rc::new(RefCell::new((Ptr::<i8>::from_string_literal(b"ins"))))
                    )))
                );
                std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::insert_38 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_19.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_20 = Rc::new(RefCell::new(3)));
                std_map_int__const_char_ptr__std_less_int___std_allocator_std_pair_const_int__const_char_ptr___::emplace_7_int_const_char__ref_arr4arr_0 ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_20.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"emp" ) , )
            });
        }
    };
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__const_char_ptr___std___cpp2rust_key_of_map_int__const_char_ptr___std_less_int___std_allocator_std_pair_const_int__const_char_ptr____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_15(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let e : Ptr< (Value<i32>, Value<Ptr< i8 >>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                printf!(
                    b"%d %s\n",
                    (*(*e.upgrade().deref()).0.borrow()),
                    (*(*e.upgrade().deref()).1.borrow()).clone()
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    0
}
pub fn make_pair_18(__return: Ptr<(Value<i32>, Value<Ptr<i8>>)>, x: LvalueRef<i32>, y: Ptr<i8>) {
    let x = x.as_pointer();
    {
        {
            let mut second: Ptr<i8> = (y).clone();
            __return.write((
                Rc::new(RefCell::new((x.read()))),
                Rc::new(RefCell::new(((second).clone()))),
            ));
            return;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>,
        (LvalueRef<i32>, Ptr<i8>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<Ptr<i8>>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<i8>>)>>,
        p: Ptr<(Value<i32>, Value<Ptr<i8>>)>,
        __args: (LvalueRef<i32>, Ptr<i8>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Ptr<i8>>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((args_2.read()))),
                Rc::new(RefCell::new((args_3))),
            ));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Ptr<i8>>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Ptr<i8>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__const_char_ptr___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
