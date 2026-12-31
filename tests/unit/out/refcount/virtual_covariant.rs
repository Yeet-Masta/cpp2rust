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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<Node>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<Node>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Ptr<Node>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<Node>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<Node>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Ptr<Node>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Ptr<Node>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Ptr<Node>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>>,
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
pub struct std___cpp2rust_key_of_map_int__Node_ptr_ {}
impl std___cpp2rust_key_of_map_int__Node_ptr_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Ptr<Node>>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Ptr< Node >>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Ptr< Node >>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Ptr< Node >>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<i32>, Value<Ptr<Node>>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Ptr<Node>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(Ptr::<Node>::null());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<i32>, Value<Ptr<Node>>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<i32>, Value<Ptr<Node>>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Ptr<Node>>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<Node>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<Node>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Ptr<Node>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<Node>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<Node>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Ptr<Node>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Ptr<Node>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__new_75_struct_std_pair_const_int__struct_Node_ptr_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_14 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__new_75_const_struct_std_pair_const_int__struct_Node_ptr__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_Node_ptr__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Ptr< Node >>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_Node_ptr_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Ptr< Node >>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__Node_ptr__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__Node_ptr__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_> for std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ {  fn upcast(__p: Ptr< std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___> for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ > ) -> Ptr< std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___>(offset_of_field!(std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___, __base))) } }
impl std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<Ptr<Node>> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Node {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Node_VTable>,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Node>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Node>),
    pub __destroy: fn(Ptr<Node>),
    pub eval: fn(LvalueRef<Const<Node>>) -> i32,
    pub clone: fn(LvalueRef<Const<Node>>) -> Ptr<Node>,
    pub label: fn(LvalueRef<Const<Node>>) -> LvalueRef<Const<Vec<i8>>>,
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        eval: |__this| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        label: |__this| Node::label(LvalueRef::bind(__this.const_cast())),
    };
    pub fn eval_virtual(this: LvalueRef<Const<Node>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().eval;
        __f(this)
    }
    pub fn clone_virtual(this: LvalueRef<Const<Node>>) -> Ptr<Node> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn label_virtual(this: LvalueRef<Const<Node>>) -> LvalueRef<Const<Vec<i8>>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().label;
        __f(this)
    }
}
impl Polymorphic for Node {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Node>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Node {
    fn delete_virtual(__p: Ptr<Node>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Node {
    fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        let _ = s_16.with(|_| ());
        return LvalueRef::bind(s_16.with(|v| v.as_pointer()));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
}
impl Destructible for Node {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
libcc2rs::shared_static!(
    static s_16: Value<Vec<i8>> = {
        let __static: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"node")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                s_16.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Num {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    pub v: i32,
}
impl Num {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Num>(c"3Num"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Num>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this| {
            Num::eval(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Num>(offset_of_field!(Num, __base)),
            ))
        },
        clone: |__this| {
            let __r = Num::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Num>(offset_of_field!(Num, __base)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base))
        },
        label: |__this| Node::label(LvalueRef::bind(__this.const_cast())),
    };
    pub fn eval_virtual(this: LvalueRef<Const<Num>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(this: LvalueRef<Const<Num>>) -> Ptr<Num> {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        (__r).map_non_null(|__p| __p.derived_ptr::<Num>(offset_of_field!(Num, __base)))
    }
}
impl Upcast<Node> for Num {
    fn upcast(__p: Ptr<Num>) -> Ptr<Node> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Num> for Node {
    fn downcast(__p: Ptr<Node>) -> Ptr<Num> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Num>(offset_of_field!(Num, __base)))
    }
}
impl Polymorphic for Num {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Num>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Num {
    fn delete_virtual(__p: Ptr<Num>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Num {
    fn destroy_virtual(this: LvalueRef<Num>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Num {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, v).write(v);
    }
    pub fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.v);
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<Num> {
        let this = this.const_cast();
        return {
            let __p = Ptr::alloc(<Num as ZeroInitialization>::zero_init());
            Num::constructor_1(__p.clone(), this.with(|__s| __s.v));
            __p
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Num>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Num>) {
        let _a0 = _a0.as_pointer();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct Bin {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    #[byte_size(8)]
    pub l: Ptr<Node>,
    #[offset(16)]
    #[byte_size(8)]
    pub r: Ptr<Node>,
    #[offset(24)]
    pub op: i8,
    #[offset(32)]
    #[byte_size(32)]
    pub lab: Vec<i8>,
}
impl Bin {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Bin>(c"3Bin"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Bin>(offset_of_field!(Bin, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Bin>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Bin>(offset_of_field!(Bin, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Bin>(offset_of_field!(Bin, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this| {
            Bin::eval(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Bin>(offset_of_field!(Bin, __base)),
            ))
        },
        clone: |__this| {
            let __r = Bin::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Bin>(offset_of_field!(Bin, __base)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base))
        },
        label: |__this| {
            Bin::label(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Bin>(offset_of_field!(Bin, __base)),
            ))
        },
    };
    pub fn eval_virtual(this: LvalueRef<Const<Bin>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(this: LvalueRef<Const<Bin>>) -> Ptr<Bin> {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        (__r).map_non_null(|__p| __p.derived_ptr::<Bin>(offset_of_field!(Bin, __base)))
    }
    pub fn label_virtual(this: LvalueRef<Const<Bin>>) -> LvalueRef<Const<Vec<i8>>> {
        Node::label_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Node> for Bin {
    fn upcast(__p: Ptr<Bin>) -> Ptr<Node> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Bin> for Node {
    fn downcast(__p: Ptr<Node>) -> Ptr<Bin> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Bin>(offset_of_field!(Bin, __base)))
    }
}
impl Polymorphic for Bin {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Bin>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Bin {
    fn delete_virtual(__p: Ptr<Bin>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Bin {
    fn destroy_virtual(this: LvalueRef<Bin>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Bin {
    pub fn constructor_1(this: Ptr<Self>, mut o: i8, mut a: Ptr<Node>, mut b: Ptr<Node>) {
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bin::__VTABLE_0));
        field!(this, l).write((a).clone());
        field!(this, r).write((b).clone());
        field!(this, op).write(o);
        field!(this, lab).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bin")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        'switch: {
            match { (this.with(|__s| __s.op) as i32) } {
                __v if __v == (('+' as i8) as i32) => {
                    return ({
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.l.clone()))) })
                    } + {
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.r.clone()))) })
                    });
                }
                __v if __v == (('*' as i8) as i32) => {
                    return ({
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.l.clone()))) })
                    } * {
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.r.clone()))) })
                    });
                }
                _ => {
                    return 0;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<Bin> {
        let this = this.const_cast();
        return {
            let __p = Ptr::alloc(<Bin as ZeroInitialization>::zero_init());
            Bin::constructor_1(
                __p.clone(),
                this.with(|__s| __s.op),
                ({ Node::clone_virtual(LvalueRef::bind(this.with(|__s| __s.l.clone()))) }),
                ({ Node::clone_virtual(LvalueRef::bind(this.with(|__s| __s.r.clone()))) }),
            );
            __p
        };
    }
    pub fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, lab).as_pointer());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Bin>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bin::__VTABLE_0));
        field!(this, l).write(_a0.with(|__s| __s.l.clone()));
        field!(this, r).write(_a0.with(|__s| __s.r.clone()));
        field!(this, op).write(_a0.with(|__s| __s.op));
        field!(this, lab).write(((*_a0.upgrade().deref()).lab).clone());
    }
}
impl Destructible for Bin {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bin::__VTABLE_0));
        {
            let __p = this.with(|__s| __s.l.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        {
            let __p = this.with(|__s| __s.r.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, lab)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct CRTP_I1_ {}
impl CRTP_I1_ {
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({
            I1::impl_(LvalueRef::bind(
                (this).derived_ptr::<I1>(offset_of_field!(I1, __base)),
            ))
        }) + 1);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct I1 {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: CRTP_I1_,
    #[offset(0)]
    pub x: i32,
}
impl Upcast<CRTP_I1_> for I1 {
    fn upcast(__p: Ptr<I1>) -> Ptr<CRTP_I1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<I1> for CRTP_I1_ {
    fn downcast(__p: Ptr<CRTP_I1_>) -> Ptr<I1> {
        (__p).map_non_null(|__p| __p.derived_ptr::<I1>(offset_of_field!(I1, __base)))
    }
}
impl I1 {
    pub fn impl_(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.x) * this.with(|__s| __s.x));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for I1 {
    fn default() -> Self {
        {
            I1 {
                __base: <CRTP_I1_>::default(),
                x: 4,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Handler_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Handler_int__VTable>,
}
pub struct Handler_int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Handler_int_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Handler_int_>),
    pub __destroy: fn(Ptr<Handler_int_>),
    pub handle: fn(LvalueRef<Handler_int_>, i32) -> i32,
}
impl Handler_int_ {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Handler_int_>(c"7HandlerIiE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        handle: |__this, __a0| Handler_int_::handle(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn handle_virtual(this: LvalueRef<Handler_int_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().handle;
        __f(this, __a0)
    }
}
impl Polymorphic for Handler_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Handler_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Handler_int_ {
    fn delete_virtual(__p: Ptr<Handler_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Handler_int_ {
    fn destroy_virtual(this: LvalueRef<Handler_int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Handler_int_ {
    pub fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = this.as_pointer();
        return t;
    }
    pub fn run(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = this.as_pointer();
        return (({ Handler_int_::handle_virtual(LvalueRef::bind(this.clone()), t) })
            + ({ Handler_int_::handle_virtual(LvalueRef::bind(this.clone()), t) }));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Handler_int_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Handler_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Handler_std_basic_string_char___VTable>,
}
pub struct Handler_std_basic_string_char___VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<Handler_std_basic_string_char__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Handler_std_basic_string_char__>),
    pub __destroy: fn(Ptr<Handler_std_basic_string_char__>),
    pub handle:
        fn(LvalueRef<Handler_std_basic_string_char__>, Ptr<Vec<i8>>, ParameterObject<Vec<i8>>),
}
impl Handler_std_basic_string_char__ {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Handler_std_basic_string_char__>(
                c"7HandlerINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = __this;
                __p.delete();
            },
            __destroy: |__this| {
                let __p = __this;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            handle: |__this, __a0, __a1| {
                Handler_std_basic_string_char__::handle(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
        };
    pub fn handle_virtual(
        this: LvalueRef<Handler_std_basic_string_char__>,
        __a0: Ptr<Vec<i8>>,
        __a1: ParameterObject<Vec<i8>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().handle;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Handler_std_basic_string_char__ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Handler_std_basic_string_char__>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Handler_std_basic_string_char__ {
    fn delete_virtual(__p: Ptr<Handler_std_basic_string_char__>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Handler_std_basic_string_char__ {
    fn destroy_virtual(this: LvalueRef<Handler_std_basic_string_char__>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Handler_std_basic_string_char__ {
    pub fn handle(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        __return.write(t.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        return;
    }
    pub fn run(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        __return .write ( { temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = ({ let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { temporary!(__tmp_6 = Rc::new(RefCell::new((((*t.upgrade().deref()) ) ).clone()))); Handler_std_basic_string_char__::handle_virtual ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ParameterObject::bind(__tmp_6.as_pointer()) , ) } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ); __s.append_chars(((*temporary!(__tmp_7, ( { temporary!(__tmp_8 = Rc::new(RefCell::new((((*t.upgrade().deref()) ) ).clone()))); Handler_std_basic_string_char__::handle_virtual ( LvalueRef::bind(this.clone()) , __tmp_7.as_pointer() , ParameterObject::bind(__tmp_8.as_pointer()) , ) } ) ) .upgrade().deref()) ).chars()); __s} } ) ;
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Handler_std_basic_string_char__>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Dbl {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Handler_int_,
}
impl Dbl {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Dbl>(c"3Dbl"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Dbl>(offset_of_field!(Dbl, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Dbl>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Dbl>(offset_of_field!(Dbl, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Dbl>(offset_of_field!(Dbl, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        handle: |__this, __a0| {
            Dbl::handle(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Dbl>(offset_of_field!(Dbl, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn handle_virtual(this: LvalueRef<Dbl>, __a0: i32) -> i32 {
        Handler_int_::handle_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Handler_int_> for Dbl {
    fn upcast(__p: Ptr<Dbl>) -> Ptr<Handler_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Dbl> for Handler_int_ {
    fn downcast(__p: Ptr<Handler_int_>) -> Ptr<Dbl> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Dbl>(offset_of_field!(Dbl, __base)))
    }
}
impl Polymorphic for Dbl {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Dbl>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Dbl {
    fn delete_virtual(__p: Ptr<Dbl>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Dbl {
    fn destroy_virtual(this: LvalueRef<Dbl>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Dbl {
    pub fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = this.as_pointer();
        return (2 * t);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Dbl>>) {
        let _a0 = _a0.const_cast();
        Handler_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Dbl>) {
        let _a0 = _a0.as_pointer();
        Handler_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Handler_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Cat {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Handler_std_basic_string_char__,
}
impl Cat {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Cat>(c"3Cat"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<Cat>(offset_of_field!(Cat, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<Cat>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<Cat>(offset_of_field!(Cat, __base));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<Cat>(offset_of_field!(Cat, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            handle: |__this, __a0, __a1| {
                Cat::handle(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<Cat>(offset_of_field!(Cat, __base)),
                    ),
                    __a0,
                    __a1,
                )
            },
        };
    pub fn handle_virtual(
        this: LvalueRef<Cat>,
        __a0: Ptr<Vec<i8>>,
        __a1: ParameterObject<Vec<i8>>,
    ) {
        Handler_std_basic_string_char__::handle_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Handler_std_basic_string_char__> for Cat {
    fn upcast(__p: Ptr<Cat>) -> Ptr<Handler_std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Cat> for Handler_std_basic_string_char__ {
    fn downcast(__p: Ptr<Handler_std_basic_string_char__>) -> Ptr<Cat> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Cat>(offset_of_field!(Cat, __base)))
    }
}
impl Polymorphic for Cat {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Cat>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Cat {
    fn delete_virtual(__p: Ptr<Cat>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Cat {
    fn destroy_virtual(this: LvalueRef<Cat>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Cat {
    pub fn handle(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        __return.write({
            let mut r = ({ (*t.upgrade().deref()).clone() });
            r.pop();
            (Ptr::<i8>::from_string_literal(b"!")).with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        });
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Cat>>) {
        let _a0 = _a0.const_cast();
        Handler_std_basic_string_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Cat>) {
        let _a0 = _a0.as_pointer();
        Handler_std_basic_string_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Handler_std_basic_string_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Cmp {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Cmp_VTable>,
}
pub struct Cmp_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Cmp>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Cmp>),
    pub __destroy: fn(Ptr<Cmp>),
    pub operator_call: fn(LvalueRef<Const<Cmp>>, i32, i32) -> bool,
}
impl Cmp {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Cmp>(c"3Cmp"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
                return Some(Box::new(__p.clone()));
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
        operator_call: |__this, __a0, __a1| {
            Cmp::operator_call(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn operator_call_virtual(this: LvalueRef<Const<Cmp>>, __a0: i32, __a1: i32) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().operator_call;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Cmp {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Cmp>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Cmp {
    fn delete_virtual(__p: Ptr<Cmp>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Cmp {
    fn destroy_virtual(this: LvalueRef<Cmp>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Cmp {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = this.const_cast();
        return (a < b);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Cmp>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
}
impl Destructible for Cmp {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Cmp::__VTABLE_0));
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
#[byte_size(8)]
pub struct Rev {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Cmp,
}
impl Rev {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Rev>(c"3Rev"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Rev>(offset_of_field!(Rev, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Rev>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Rev>(offset_of_field!(Rev, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Rev>(offset_of_field!(Rev, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        operator_call: |__this, __a0, __a1| {
            Rev::operator_call(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Rev>(offset_of_field!(Rev, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn operator_call_virtual(this: LvalueRef<Const<Rev>>, __a0: i32, __a1: i32) -> bool {
        Cmp::operator_call_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Cmp> for Rev {
    fn upcast(__p: Ptr<Rev>) -> Ptr<Cmp> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Rev> for Cmp {
    fn downcast(__p: Ptr<Cmp>) -> Ptr<Rev> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Rev>(offset_of_field!(Rev, __base)))
    }
}
impl Polymorphic for Rev {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Rev>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Rev {
    fn delete_virtual(__p: Ptr<Rev>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Rev {
    fn destroy_virtual(this: LvalueRef<Rev>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Rev {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = this.const_cast();
        return (a > b);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Rev>>) {
        let _a0 = _a0.const_cast();
        Cmp::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Rev>) {
        let _a0 = _a0.as_pointer();
        Cmp::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Cmp::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
}
pub fn ask_17(c: LvalueRef<Const<Cmp>>, mut a: i32, mut b: i32) -> bool {
    let c = c.const_cast();
    return ({ Cmp::operator_call_virtual(LvalueRef::bind((c).clone()), a, b) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Acc {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Acc_VTable>,
    #[offset(8)]
    bal: i32,
}
pub struct Acc_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Acc>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Acc>),
    pub __destroy: fn(Ptr<Acc>),
    pub fee: fn(LvalueRef<Const<Acc>>) -> i32,
    pub wd_3: fn(LvalueRef<Acc>, i32),
}
impl Acc {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Acc>(c"3Acc"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
                return Some(Box::new(__p.clone()));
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
        fee: |__this| Acc::fee(LvalueRef::bind(__this.const_cast())),
        wd_3: |__this, __a0| Acc::wd_3(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn fee_virtual(this: LvalueRef<Const<Acc>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().fee;
        __f(this)
    }
    pub fn wd_3_virtual(this: LvalueRef<Acc>, __a0: i32) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().wd_3;
        __f(this, __a0)
    }
}
impl Polymorphic for Acc {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Acc>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Acc {
    fn delete_virtual(__p: Ptr<Acc>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Acc {
    fn destroy_virtual(this: LvalueRef<Acc>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Acc {
    fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn constructor_1(this: Ptr<Self>, mut b: i32) {
        field!(this, __vptr).write(VPtr::new(&Acc::__VTABLE_0));
        field!(this, bal).write(b);
    }
    pub fn wd_3(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        let __rhs = (x + ({ Acc::fee_virtual(LvalueRef::bind(this.clone())) }));
        {
            field!(this, bal).with_mut(|__v| *__v = *__v - __rhs)
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.bal);
    }
    pub fn wd_5(this: LvalueRef<Self>, mut d: f64) {
        let this = this.as_pointer();
        {
            field!(this, bal).with_mut(|__v| *__v = *__v - (d as i32))
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Acc>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Acc::__VTABLE_0));
        field!(this, bal).write(_a0.with(|__s| __s.bal));
    }
}
impl Destructible for Acc {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Acc::__VTABLE_0));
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
pub struct Sav {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Acc,
}
impl Sav {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Sav>(c"3Sav"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Sav>(offset_of_field!(Sav, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Sav>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Sav>(offset_of_field!(Sav, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Sav>(offset_of_field!(Sav, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        fee: |__this| {
            Sav::fee(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sav>(offset_of_field!(Sav, __base)),
            ))
        },
        wd_3: |__this, __a0| {
            Sav::wd(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Sav>(offset_of_field!(Sav, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn fee_virtual(this: LvalueRef<Const<Sav>>) -> i32 {
        Acc::fee_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn wd_virtual(this: LvalueRef<Sav>, __a0: i32) {
        Acc::wd_3_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Acc> for Sav {
    fn upcast(__p: Ptr<Sav>) -> Ptr<Acc> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Sav> for Acc {
    fn downcast(__p: Ptr<Acc>) -> Ptr<Sav> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Sav>(offset_of_field!(Sav, __base)))
    }
}
impl Polymorphic for Sav {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Sav>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Sav {
    fn delete_virtual(__p: Ptr<Sav>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Sav {
    fn destroy_virtual(this: LvalueRef<Sav>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Sav {
    fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 5;
    }
    pub fn wd(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        if (x > 10) {
            ({ Acc::wd_3(LvalueRef::bind(field_ptr!(this, __base)), x) });
        } else {
            {
                field!(field!(this, __base), bal).with_mut(|__v| *__v = *__v - 1)
            };
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Sav>>) {
        let _a0 = _a0.const_cast();
        Acc::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Sav>) {
        let _a0 = _a0.as_pointer();
        Acc::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, mut __a0: i32) {
        Acc::constructor_1(field_ptr!(this, __base), __a0);
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Log {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Log_VTable>,
}
pub struct Log_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Log>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Log>),
    pub __destroy: fn(Ptr<Log>),
    pub id: fn(LvalueRef<Log>) -> i32,
}
impl Log {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log>(c"3Log"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Log>() {
                return Some(Box::new(__p.clone()));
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
        id: |__this| Log::id(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn id_virtual(this: LvalueRef<Log>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().id;
        __f(this)
    }
}
impl Polymorphic for Log {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Log>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Log {
    fn delete_virtual(__p: Ptr<Log>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Log {
    fn destroy_virtual(this: LvalueRef<Log>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Log {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*cnt_18.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Log>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*cnt_18.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
}
impl Destructible for Log {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*cnt_18.with(Value::clone).borrow_mut()).postfix_dec();
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
libcc2rs::shared_static!(
    pub static cnt_18: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Log2 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Log,
}
impl Log2 {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log2>(c"4Log2"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Log2>(offset_of_field!(Log2, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Log2>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Log>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Log2>(offset_of_field!(Log2, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Log2>(offset_of_field!(Log2, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| {
            Log2::id(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Log2>(offset_of_field!(Log2, __base)),
            ))
        },
    };
    pub fn id_virtual(this: LvalueRef<Log2>) -> i32 {
        Log::id_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Log> for Log2 {
    fn upcast(__p: Ptr<Log2>) -> Ptr<Log> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Log2> for Log {
    fn downcast(__p: Ptr<Log>) -> Ptr<Log2> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Log2>(offset_of_field!(Log2, __base)))
    }
}
impl Polymorphic for Log2 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Log2>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Log2 {
    fn delete_virtual(__p: Ptr<Log2>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Log2 {
    fn destroy_virtual(this: LvalueRef<Log2>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Log2 {
    pub fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 2;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Log2>>) {
        let _a0 = _a0.const_cast();
        Log::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Log2>) {
        let _a0 = _a0.as_pointer();
        Log::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Log::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: Ptr<Node> = ({
        let __p = Ptr::alloc(<Bin as ZeroInitialization>::zero_init());
        Bin::constructor_1(
            __p.clone(),
            ('+' as i8),
            ({
                let __p = Ptr::alloc(<Num as ZeroInitialization>::zero_init());
                Num::constructor_1(__p.clone(), 3);
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            ({
                let __p = Ptr::alloc(<Bin as ZeroInitialization>::zero_init());
                Bin::constructor_1(
                    __p.clone(),
                    ('*' as i8),
                    ({
                        let __p = Ptr::alloc(<Num as ZeroInitialization>::zero_init());
                        Num::constructor_1(__p.clone(), 4);
                        __p
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                    ({
                        let __p = Ptr::alloc(<Num as ZeroInitialization>::zero_init());
                        Num::constructor_1(__p.clone(), 5);
                        __p
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
        __p
    })
    .map_non_null(|__p| field_ptr!(__p, __base));
    let mut c: Ptr<Node> = ({ Node::clone_virtual(LvalueRef::bind((n).clone())) });
    printf!(
        b"%d ",
        ({ Node::eval_virtual(LvalueRef::bind((n).clone()),) })
    );
    {
        let __p = (n).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    printf!(
        b"%d %s\n",
        ({ Node::eval_virtual(LvalueRef::bind((c).clone()),) }),
        (({ Node::label_virtual(LvalueRef::bind((c).clone()),) })
            .const_cast()
            .decay())
    );
    let mut b: Ptr<Bin> =
        (c).map_non_null(|__p| __p.derived_ptr::<Bin>(offset_of_field!(Bin, __base)));
    let mut b2: Ptr<Bin> = ({ Bin::clone_virtual(LvalueRef::bind((b).clone())) });
    printf!(
        b"%c %d %s\n",
        (b2.with(|__s| __s.op) as i32),
        ({ Node::eval_virtual(LvalueRef::bind(b2.with(|__s| __s.l.clone())),) }),
        (({ Node::label_virtual(LvalueRef::bind(b2.with(|__s| __s.l.clone())),) })
            .const_cast()
            .decay())
    );
    {
        let __p = (b2).clone();
        if !__p.is_null() {
            let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    {
        let __p = (c).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    let i: Value<I1> = Rc::new(RefCell::new(<I1>::default()));
    printf!(
        b"%d\n",
        ({ CRTP_I1_::call(LvalueRef::bind(field_ptr!(i.as_pointer(), __base)),) })
    );
    object!(d, Dbl::constructor_1());
    object!(k, Cat::constructor_1());
    {
        temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %s\n",
            ({ Handler_int_::run(LvalueRef::bind(field_ptr!(d.as_pointer(), __base)), 3,) }),
            (temporary!(
                __tmp_9,
                ({
                    temporary!(
                        __tmp_10 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    Handler_std_basic_string_char__::run(
                        LvalueRef::bind(field_ptr!(k.as_pointer(), __base)),
                        __tmp_9.as_pointer(),
                        ParameterObject::bind(__tmp_10.as_pointer()),
                    )
                })
            )
            .decay())
        )
    };
    let h: Ptr<Handler_int_> = field_ptr!(d.as_pointer(), __base);
    printf!(
        b"%d\n",
        ({ Handler_int_::handle_virtual(LvalueRef::bind((h).clone()), 5,) })
    );
    object!(r, Rev::constructor_1());
    object!(q, Cmp::constructor_1());
    printf!(
        b"%d %d\n",
        (({ ask_17(LvalueRef::bind(field_ptr!(r.as_pointer(), __base)), 1, 2,) }) as i32),
        (({ ask_17(LvalueRef::bind(q.as_pointer()), 1, 2,) }) as i32)
    );
    object!(s, Sav::constructor_4(100));
    let mut a: Ptr<Acc> = (field_ptr!(s.as_pointer(), __base));
    ({ Acc::wd_3_virtual(LvalueRef::bind((a).clone()), 20) });
    ({ Acc::wd_3_virtual(LvalueRef::bind((a).clone()), 5) });
    ({ Acc::wd_5(LvalueRef::bind((a).clone()), 2.5_f64) });
    printf!(b"%d\n", ({ Acc::get(LvalueRef::bind((a).clone()),) }));
    {
        object!(l, Log2::constructor_1());
        object!(
            m,
            Log::constructor_2(LvalueRef::bind(field_ptr!(l.as_pointer(), __base)))
        );
        let mut p: Ptr<Log> = (field_ptr!(l.as_pointer(), __base));
        printf!(
            b"%d %d %d\n",
            cnt_18.with(|rc| *rc.borrow()),
            ({ Log::id_virtual(LvalueRef::bind((p).clone()),) }),
            ({ Log::id(LvalueRef::bind(m.as_pointer()),) })
        );
        let arr: Value<Box<[Log2]>> = Rc::new(RefCell::new(
            (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        for __tmp_11 in 0..3 {
            Log2::constructor_1(arr.as_pointer().decay().offset(__tmp_11));
        }
        let _dtor_arr = DestroyGuard::new(&arr);
        let z: Ptr<Log> = field_ptr!(arr.decay().offset(1), __base);
        printf!(
            b"%d %d\n",
            cnt_18.with(|rc| *rc.borrow()),
            ({ Log::id_virtual(LvalueRef::bind((z).clone()),) })
        );
    }
    printf!(b"%d\n", cnt_18.with(|rc| *rc.borrow()));
    object!(mm, std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___::constructor_1());
    {
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = ({
            let __p = Ptr::alloc(<Num as ZeroInitialization>::zero_init());
            Num::constructor_1(__p.clone(), 9);
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        (( { temporary!(__tmp_12 = Rc::new(RefCell::new(1 ))); std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ :: operator_index_4 ( LvalueRef::bind(mm .as_pointer() ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , ) } ) ).as_pointer() .write( __rhs )
    };
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                Node::eval_virtual ( LvalueRef::bind(((( { temporary!(__tmp_13 = Rc::new(RefCell::new(1 ))); std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ :: operator_index_4 ( LvalueRef::bind(mm .as_pointer() ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) ).as_pointer().read()) ) , )
            })
        )
    };
    {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = ((( { temporary!(__tmp_14 = Rc::new(RefCell::new(1 ))); std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ :: operator_index_4 ( LvalueRef::bind(mm .as_pointer() ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , ) } ) ).as_pointer().read()) ;
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        }
    };
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Ptr<Node>>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Ptr<Node>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = cnt_18.with(|_| ());
}
