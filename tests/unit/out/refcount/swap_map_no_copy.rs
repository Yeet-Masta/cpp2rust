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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Tracked>);
    type Pointer = Ptr<(Value<i32>, Value<Tracked>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Tracked>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Tracked>);
    type Pointer = Ptr<(Value<i32>, Value<Tracked>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Tracked>)>>;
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Tracked__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Tracked__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Tracked__::constructor_2_1(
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Tracked>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Tracked__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Tracked__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Tracked__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
    args: RvalueRef<(Value<i32>, Value<Tracked>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Tracked__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Tracked__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Tracked__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Tracked>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Tracked>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Tracked>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Tracked>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Tracked>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_swap_allocators_9(
    a: LvalueRef<CxxAllocator<(Value<i32>, Value<Tracked>)>>,
    b: LvalueRef<CxxAllocator<(Value<i32>, Value<Tracked>)>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__Tracked_ {}
impl std___cpp2rust_key_of_map_int__Tracked_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Tracked>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Tracked>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Tracked>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Tracked>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Tracked>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Tracked>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Tracked>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<Tracked>::default());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<Tracked>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Tracked__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Tracked__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__Tracked__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_10(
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
pub fn __cpp2rust_tree_previous_11(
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
pub fn __cpp2rust_tree_replace_12(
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
pub fn __cpp2rust_tree_rotate_left_13(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_12((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_14(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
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
                ({ __cpp2rust_tree_rotate_left_13((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_14((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_14((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_13((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Tracked>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__Tracked__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Tracked>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__Tracked__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_10(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_10(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Tracked>);
    type Pointer = Ptr<(Value<i32>, Value<Tracked>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Tracked>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Tracked>);
    type Pointer = Ptr<(Value<i32>, Value<Tracked>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Tracked>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Tracked>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_16 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__new_75_struct_std_pair_const_int__struct_Tracked_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Tracked__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_11 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_15 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Tracked__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__new_75_const_struct_std_pair_const_int__struct_Tracked__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Tracked__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_Tracked__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Tracked>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_Tracked_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Tracked>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Tracked__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__Tracked__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__Tracked__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_> for std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ {  fn upcast(__p: Ptr< std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___> for std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ > ) -> Ptr< std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___>(offset_of_field!(std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___, __base))) } }
impl std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
pub fn swap_17(
    a: LvalueRef<std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___>,
    b: LvalueRef<std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::swap ( LvalueRef::bind(field_ptr!(a , __base) ) , LvalueRef ::bind ( field_ptr!(b , __base) ) , )
    });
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
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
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
        let mut old: Ptr<i32> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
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
    pub fn constructor_1_1(this: Ptr<Self>) {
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
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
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
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_18(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
libcc2rs::shared_static!(
    pub static copies_19: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_19.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Tracked>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Tracked>>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_19.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return LvalueRef::bind((this).clone());
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Tracked,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Tracked,
}
impl Pair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Pair>>) {
        let _a0 = _a0.const_cast();
        Tracked::constructor_3(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        Tracked::constructor_3(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Pair>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_4(field_ptr!(this, x), RvalueRef::bind(field_ptr!(_a0, x)));
        Tracked::constructor_4(field_ptr!(this, y), RvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Pair {
    fn default() -> Self {
        {
            Pair {
                x: <Tracked>::default(),
                y: <Tracked>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Arrays {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub a: Box<[Tracked]>,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub b: Box<[Tracked]>,
}
impl Arrays {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Arrays>>) {
        let _a0 = _a0.const_cast();
        for __tmp_6 in 0..2 {
            Tracked::constructor_3(
                field_ptr!(this, a).decay().offset(__tmp_6),
                LvalueRef::bind(array_field_ptr!(_a0, a).offset(__tmp_6)),
            );
        }
        for __tmp_7 in 0..2 {
            Tracked::constructor_3(
                field_ptr!(this, b).decay().offset(__tmp_7),
                LvalueRef::bind(array_field_ptr!(_a0, b).offset(__tmp_7)),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Arrays>) {
        let _a0 = _a0.as_pointer();
        for __tmp_8 in 0..2 {
            Tracked::constructor_4(
                field_ptr!(this, a).decay().offset(__tmp_8),
                RvalueRef::bind(array_field_ptr!(_a0, a).offset(__tmp_8)),
            );
        }
        for __tmp_9 in 0..2 {
            Tracked::constructor_4(
                field_ptr!(this, b).decay().offset(__tmp_9),
                RvalueRef::bind(array_field_ptr!(_a0, b).offset(__tmp_9)),
            );
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arrays {
    fn default() -> Self {
        {
            Arrays {
                a: (0..2)
                    .map(|_| <Tracked>::default())
                    .collect::<Box<[Tracked]>>(),
                b: (0..2)
                    .map(|_| <Tracked>::default())
                    .collect::<Box<[Tracked]>>(),
            }
        }
    }
}
libcc2rs::shared_static!(
    pub static copy_only_copies_20: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static copy_only_dtors_21: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(4)]
pub struct CopyOnly {
    #[offset(0)]
    pub v: i32,
}
impl CopyOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<CopyOnly>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_only_copies_20.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for CopyOnly {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*copy_only_dtors_21.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<CopyOnly>>) -> LvalueRef<CopyOnly> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_only_copies_20.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct CopyOnlyPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: CopyOnly,
    #[offset(4)]
    #[byte_size(4)]
    pub y: CopyOnly,
}
impl CopyOnlyPair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<CopyOnlyPair>>) {
        let _a0 = _a0.const_cast();
        CopyOnly::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        CopyOnly::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<CopyOnlyPair>) {
        let _a0 = _a0.as_pointer();
        CopyOnly::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        CopyOnly::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
}
libcc2rs::shared_static!(
    pub static moves_22: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static move_assigns_23: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static moved_dtors_24: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Moved {
    #[offset(0)]
    pub v: i32,
}
impl Moved {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Moved>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_19.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Moved>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*moves_22.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Moved {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Moved>>) -> LvalueRef<Moved> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_19.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Moved {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Moved>) -> LvalueRef<Moved> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_23.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Moved {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*moved_dtors_24.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct MovedPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Moved,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Moved,
}
impl MovedPair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<MovedPair>>) {
        let _a0 = _a0.const_cast();
        Moved::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        Moved::constructor_2(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MovedPair>) {
        let _a0 = _a0.as_pointer();
        Moved::constructor_3(field_ptr!(this, x), RvalueRef::bind(field_ptr!(_a0, x)));
        Moved::constructor_3(field_ptr!(this, y), RvalueRef::bind(field_ptr!(_a0, y)));
    }
}
pub fn swapped_once_25() -> bool {
    let mut ok: bool = (moves_22.with(|rc| *rc.borrow()) == 1)
        && (move_assigns_23.with(|rc| *rc.borrow()) == 2)
        && (moved_dtors_24.with(|rc| *rc.borrow()) == 1);
    moves_22.with(|rc| {
        *rc.borrow_mut() = {
            move_assigns_23.with(|rc| {
                *rc.borrow_mut() = {
                    moved_dtors_24.with(|rc| *rc.borrow_mut() = 0);
                    moved_dtors_24.with(|rc| *rc.borrow())
                }
            });
            move_assigns_23.with(|rc| *rc.borrow())
        }
    });
    return ok;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub p: std_unique_ptr_int__std_default_delete_int__,
}
impl Owner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, p),
            RvalueRef::bind(field_ptr!(_a0, p)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(field_ptr!(this, p));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Tracked::constructor_2(1));
    object!(b, Tracked::constructor_2(2));
    swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*a.borrow()).v } == 2) && ({ (*b.borrow()).v } == 1)));
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    object!(m1, std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::constructor_1());
    {
        temporary!(__tmp_10: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_10, Tracked::constructor_2(__tmp_10.as_pointer(), 10));
            assign!(*(( { temporary!(__tmp_11 = Rc::new(RefCell::new(1 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m1 .as_pointer() ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_10))
        })
    };
    {
        temporary!(__tmp_12: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_12, Tracked::constructor_2(__tmp_12.as_pointer(), 20));
            assign!(*(( { temporary!(__tmp_13 = Rc::new(RefCell::new(2 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m1 .as_pointer() ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_12))
        })
    };
    object!(m2, std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::constructor_1());
    {
        temporary!(__tmp_14: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_14, Tracked::constructor_2(__tmp_14.as_pointer(), 30));
            assign!(*(( { temporary!(__tmp_15 = Rc::new(RefCell::new(3 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m2 .as_pointer() ) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_14))
        })
    };
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        swap(((( { temporary!(__tmp_16 = Rc::new(RefCell::new(1 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m1 .as_pointer() ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) ).as_pointer() ).bind_lvalue(), ((( { temporary!(__tmp_17 = Rc::new(RefCell::new(2 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m1 .as_pointer() ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , ) } ) ).as_pointer() ).bind_lvalue())
    };
    {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( (( { temporary!(__tmp_18 = Rc::new(RefCell::new(1 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m1 .as_pointer() ) , RvalueRef ::bind ( __tmp_18.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . v ) == 20 ) ) && ( ( (( { temporary!(__tmp_19 = Rc::new(RefCell::new(2 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m1 .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . v ) == 10 ) ) ))
    };
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    ({
        swap_17(
            LvalueRef::bind(m1.as_pointer()),
            LvalueRef::bind(m2.as_pointer()),
        )
    });
    {
        temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(field_ptr!(m1 .as_pointer() , __base) ) , ) } ) == 1_usize ) ) && ( ( (( { temporary!(__tmp_20 = Rc::new(RefCell::new(3 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m1 .as_pointer() ) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . v ) == 30 ) ) ))
    };
    {
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(field_ptr!(m2 .as_pointer() , __base) ) , ) } ) == 2_usize ) ) && ( ( (( { temporary!(__tmp_21 = Rc::new(RefCell::new(1 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m2 .as_pointer() ) , RvalueRef ::bind ( __tmp_21.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . v ) == 20 ) ) && ( ( (( { temporary!(__tmp_22 = Rc::new(RefCell::new(2 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(m2 .as_pointer() ) , RvalueRef ::bind ( __tmp_22.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . v ) == 10 ) ) ))
    };
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Tracked::constructor_2(arr.as_pointer().decay().offset(0), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(1), 2);
        Tracked::constructor_2(arr.as_pointer().decay().offset(2), 3);
    };
    swap(
        (arr.decay().offset(0)).bind_lvalue(),
        (arr.decay().offset(2)).bind_lvalue(),
    );
    assert!(
        (({ (*arr.borrow())[(0) as usize].v } == 3) && ({ (*arr.borrow())[(2) as usize].v } == 1))
    );
    swap(
        (arr.decay().offset(1)).bind_lvalue(),
        (arr.decay().offset(1)).bind_lvalue(),
    );
    assert!(({ (*arr.borrow())[(1) as usize].v } == 2));
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    object!(mut vec_, (CxxVector<Tracked>), |vec_| CxxVector::construct(
        (vec_),
        ()
    ));
    CxxVector::emplace_back(
        (&mut vec_),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(4))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (&mut vec_),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(5))).as_pointer(),
        ),),
    );
    swap(
        ((vec_).element((0_usize))).bind_lvalue(),
        ((vec_).element((1_usize))).bind_lvalue(),
    );
    assert!(
        (((vec_).element((0_usize)).with(|__s| __s.v) == 5)
            && ((vec_).element((1_usize)).with(|__s| __s.v) == 4))
    );
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    let pairs: Value<Box<[Pair]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(0), x), 6);
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(0), y), 7);
        };
        {
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(1), x), 8);
            Tracked::constructor_2(field_ptr!(pairs.as_pointer().decay().offset(1), y), 9);
        };
    };
    object!(p, (Pair), |p| {
        Tracked::constructor_2(field_ptr!(p.clone(), x), 10);
        Tracked::constructor_2(field_ptr!(p.clone(), y), 11);
    });
    swap(
        (field_ptr!(pairs.decay().offset(0), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*pairs.borrow())[(0) as usize].x.v } == 11) && ({ (*p.borrow()).y.v } == 6)));
    swap(
        (pairs.decay().offset(0)).bind_lvalue(),
        (pairs.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*pairs.borrow())[(0) as usize].x.v } == 8)
            && ({ (*pairs.borrow())[(1) as usize].x.v } == 11))
    );
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    swap(
        (field_ptr!(p.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*p.borrow()).x.v } == 6) && ({ (*p.borrow()).y.v } == 10)));
    swap(
        (field_ptr!(pairs.decay().offset(0), x)).bind_lvalue(),
        (field_ptr!(pairs.decay().offset(1), y)).bind_lvalue(),
    );
    assert!(
        (({ (*pairs.borrow())[(0) as usize].x.v } == 7)
            && ({ (*pairs.borrow())[(1) as usize].y.v } == 8))
    );
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    let arrays: Value<Arrays> = Rc::new(RefCell::new(<Arrays>::default()));
    field!(array_elem!(arrays.as_pointer(), a, 0), v).write(1);
    field!(array_elem!(arrays.as_pointer(), b, 1), v).write(2);
    swap(
        (array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize)).bind_lvalue(),
        (array_field_ptr!(arrays.as_pointer(), b).offset((1) as isize)).bind_lvalue(),
    );
    assert!(
        ((array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 2)
            && (array_elem!(arrays.as_pointer(), b, 1).with(|__s| __s.v) == 1))
    );
    swap(
        (array_field_ptr!(arrays.as_pointer(), a).offset((0) as isize)).bind_lvalue(),
        (array_field_ptr!(arrays.as_pointer(), a).offset((1) as isize)).bind_lvalue(),
    );
    assert!(
        ((array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 0)
            && (array_elem!(arrays.as_pointer(), a, 1).with(|__s| __s.v) == 2))
    );
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    object!(mut grid, (CxxVector<CxxVector<Tracked>>), |grid| {
        CxxVector::construct((grid), ((2_usize),))
    });
    CxxVector::emplace_back(
        ((grid).element((0_usize))).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        ((grid).element((0_usize))).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(2))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        ((grid).element((1_usize))).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(3))).as_pointer(),
        ),),
    );
    swap(
        ({ (*(grid).element((0_usize)).upgrade().deref()).element((1_usize)) }).bind_lvalue(),
        ({ (*(grid).element((1_usize)).upgrade().deref()).element((0_usize)) }).bind_lvalue(),
    );
    assert!(
        ((({ (*(grid).element((0_usize)).upgrade().deref()).element((1_usize)) })
            .with(|__s| __s.v)
            == 3)
            && (({ (*(grid).element((1_usize)).upgrade().deref()).element((0_usize)) })
                .with(|__s| __s.v)
                == 2))
    );
    swap(
        ((grid).element((0_usize))).bind_lvalue(),
        ((grid).element((1_usize))).bind_lvalue(),
    );
    assert!(
        ({
            ((*(grid).element((0_usize)).upgrade().deref()).size() == 1_usize)
                && (({ (*(grid).element((0_usize)).upgrade().deref()).element((0_usize)) })
                    .with(|__s| __s.v)
                    == 2)
        })
    );
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    let maps: Value<
        Box<[std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___]>,
    > = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_23 in 0..2 {
        std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::constructor_1(maps.as_pointer().decay().offset(__tmp_23)) ;
    }
    let _dtor_maps = DestroyGuard::new(&maps);
    {
        temporary!(__tmp_24: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_24, Tracked::constructor_2(__tmp_24.as_pointer(), 1));
            assign!(*(( { temporary!(__tmp_25 = Rc::new(RefCell::new(1 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(maps .decay() .offset(0 ) ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_24))
        })
    };
    {
        temporary!(__tmp_26: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_26, Tracked::constructor_2(__tmp_26.as_pointer(), 2));
            assign!(*(( { temporary!(__tmp_27 = Rc::new(RefCell::new(2 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(maps .decay() .offset(1 ) ) , RvalueRef ::bind ( __tmp_27.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_26))
        })
    };
    ({
        swap_17(
            LvalueRef::bind(maps.decay().offset(0)),
            LvalueRef::bind(maps.decay().offset(1)),
        )
    });
    {
        temporary!(__tmp_28: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(field_ptr!(maps .decay() .offset(0 ) , __base) ) , ) } ) == 1_usize ) ) && ( ( (( { temporary!(__tmp_28 = Rc::new(RefCell::new(2 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(maps .decay() .offset(0 ) ) , RvalueRef ::bind ( __tmp_28.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . v ) == 2 ) ) ))
    };
    {
        temporary!(__tmp_29: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ( { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(field_ptr!(maps .decay() .offset(1 ) , __base) ) , ) } ) == 1_usize ) ) && ( ( (( { temporary!(__tmp_29 = Rc::new(RefCell::new(1 ))); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_4 ( LvalueRef::bind(maps .decay() .offset(1 ) ) , RvalueRef ::bind ( __tmp_29.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . v ) == 1 ) ) ))
    };
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    swap(
        (c1.as_pointer()).bind_lvalue(),
        (c2.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*c1.borrow()).v } == 2) && ({ (*c2.borrow()).v } == 1)));
    assert!(
        ((copy_only_copies_20.with(|rc| *rc.borrow()) == 3)
            && (copy_only_dtors_21.with(|rc| *rc.borrow()) == 1))
    );
    object!(cp, (CopyOnlyPair), |cp| {
        CopyOnly::constructor_1(field_ptr!(cp.clone(), x), 3);
        CopyOnly::constructor_1(field_ptr!(cp.clone(), y), 4);
    });
    swap(
        (field_ptr!(cp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(cp.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*cp.borrow()).x.v } == 4) && ({ (*cp.borrow()).y.v } == 3)));
    assert!(
        ((copy_only_copies_20.with(|rc| *rc.borrow()) == 6)
            && (copy_only_dtors_21.with(|rc| *rc.borrow()) == 2))
    );
    let carr: Value<Box<[CopyOnly]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        CopyOnly::constructor_1(carr.as_pointer().decay().offset(0), 5);
        CopyOnly::constructor_1(carr.as_pointer().decay().offset(1), 6);
    };
    let _dtor_carr = DestroyGuard::new(&carr);
    swap(
        (carr.decay().offset(0)).bind_lvalue(),
        (carr.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*carr.borrow())[(0) as usize].v } == 6)
            && ({ (*carr.borrow())[(1) as usize].v } == 5))
    );
    assert!(
        ((copy_only_copies_20.with(|rc| *rc.borrow()) == 9)
            && (copy_only_dtors_21.with(|rc| *rc.borrow()) == 3))
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv2.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*mv1.borrow()).v } == 2) && ({ (*mv2.borrow()).v } == 1)));
    assert!(({ swapped_once_25() }));
    object!(mp, (MovedPair), |mp| {
        Moved::constructor_1(field_ptr!(mp.clone(), x), 3);
        Moved::constructor_1(field_ptr!(mp.clone(), y), 4);
    });
    swap(
        (field_ptr!(mp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(mp.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*mp.borrow()).x.v } == 4) && ({ (*mp.borrow()).y.v } == 3)));
    assert!(({ swapped_once_25() }));
    let marr: Value<Box<[Moved]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Moved::constructor_1(marr.as_pointer().decay().offset(0), 5);
        Moved::constructor_1(marr.as_pointer().decay().offset(1), 6);
    };
    let _dtor_marr = DestroyGuard::new(&marr);
    swap(
        (marr.decay().offset(0)).bind_lvalue(),
        (marr.decay().offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*marr.borrow())[(0) as usize].v } == 6)
            && ({ (*marr.borrow())[(1) as usize].v } == 5))
    );
    assert!(({ swapped_once_25() }));
    swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv1.as_pointer()).bind_lvalue(),
    );
    assert!(({ (*mv1.borrow()).v } == 2));
    assert!(({ swapped_once_25() }));
    assert!((copies_19.with(|rc| *rc.borrow()) == 0));
    object!(o1, (Owner), |o1| {
        temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ({
                temporary!(__tmp_30 = Rc::new(RefCell::new(1)));
                make_unique_18(
                    field_ptr!(o1.clone(), p),
                    RvalueRef::bind(__tmp_30.as_pointer()),
                )
            });
        }
    });
    object!(o2, (Owner), |o2| {
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ({
                temporary!(__tmp_31 = Rc::new(RefCell::new(2)));
                make_unique_18(
                    field_ptr!(o2.clone(), p),
                    RvalueRef::bind(__tmp_31.as_pointer()),
                )
            });
        }
    });
    swap(
        (o1.as_pointer()).bind_lvalue(),
        (o2.as_pointer()).bind_lvalue(),
    );
    assert!(
        (((({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                field_ptr!(o1.as_pointer(), p),
            ))
        })
        .as_pointer()
        .read())
            == 2)
            && ((({
                std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                    field_ptr!(o2.as_pointer(), p),
                ))
            })
            .as_pointer()
            .read())
                == 1))
    );
    return copies_19.with(|rc| *rc.borrow());
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Tracked
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Tracked::constructor_2(__p.clone(), (args.read()));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Tracked>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Tracked>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Tracked::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Tracked::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Pair::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for CopyOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        CopyOnly::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Moved {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Moved::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Owner {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Owner::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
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
    let _ = copies_19.with(|_| ());
    let _ = copy_only_copies_20.with(|_| ());
    let _ = copy_only_dtors_21.with(|_| ());
    let _ = moves_22.with(|_| ());
    let _ = move_assigns_23.with(|_| ());
    let _ = moved_dtors_24.with(|_| ());
}
