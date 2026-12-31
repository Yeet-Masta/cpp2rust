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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Key>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Key>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_Key_ {}
impl std_less_Key_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Key>>,
        b: LvalueRef<Const<Key>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ Key::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Key>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Key__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Key>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Key__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<Key>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Key__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
    args: RvalueRef<(Value<Key>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Key__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_5(
    __return: Ptr<CxxAllocator<(Value<Key>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<Key>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Key>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<(Value<Key>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Key>, Value<i32>)>>>,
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
pub struct std___cpp2rust_key_of_map_Key__int_ {}
impl std___cpp2rust_key_of_map_Key__int_ {
    pub fn key(value: LvalueRef<Const<(Value<Key>, Value<i32>)>>) -> LvalueRef<Const<Key>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Key>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Key>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Key>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_4 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Key>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___std_allocator_std_pair_const_Key__int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<Key>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<Key>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<Key>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            Key::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                LvalueRef::bind((key).clone()),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<Key>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            Key::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                RvalueRef::bind((key).clone()),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<Key>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_Key__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_Key__int__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_Key__int__>>,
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
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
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
pub fn __cpp2rust_tree_is_black_16(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(link.with(|__s| __s.red)));
}
pub fn __cpp2rust_tree_erase_17(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if ({ (link).clone() } == { header.with(|__s| __s.left.clone()) }) {
        let __rhs = if ({ header.with(|__s| __s.left.clone()) } == {
            header.with(|__s| __s.right.clone())
        }) {
            (header).clone()
        } else {
            ({ __cpp2rust_tree_next_10((link).clone()) })
        };
        field!(header, left).write(__rhs);
        if ({ header.with(|__s| __s.left.clone()) } == { (header).clone() }) {
            field!(header, right).write((header).clone());
        }
    } else if ({ (link).clone() } == { header.with(|__s| __s.right.clone()) }) {
        let __rhs = ({ __cpp2rust_tree_previous_11((link).clone()) });
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((link.with(|__s| __s.left.clone())).is_null())
        || ((link.with(|__s| __s.right.clone())).is_null())
    {
        child = if !((link.with(|__s| __s.left.clone())).is_null()) {
            link.with(|__s| __s.left.clone())
        } else {
            link.with(|__s| __s.right.clone())
        };
        parent = link.with(|__s| __s.parent.clone());
        was_black = !(link.with(|__s| __s.red));
        ({ __cpp2rust_tree_replace_12((header).clone(), (link).clone(), (child).clone()) });
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
        'loop_: while !((next.with(|__s| __s.left.clone())).is_null()) {
            next = next.with(|__s| __s.left.clone());
        }
        child = next.with(|__s| __s.right.clone());
        was_black = !(next.with(|__s| __s.red));
        if ({ next.with(|__s| __s.parent.clone()) } == { (link).clone() }) {
            parent = (next).clone();
        } else {
            parent = next.with(|__s| __s.parent.clone());
            ({ __cpp2rust_tree_replace_12((header).clone(), (next).clone(), (child).clone()) });
            field!(next, right).write(link.with(|__s| __s.right.clone()));
            field!(next.with(|__s| __s.right.clone()), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_12((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(link.with(|__s| __s.left.clone()));
        field!(next.with(|__s| __s.left.clone()), parent).write((next).clone());
        field!(next, red).write(link.with(|__s| __s.red));
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { header.with(|__s| __s.parent.clone()) })
        && ({ __cpp2rust_tree_is_black_16((child).clone()) })
    {
        if ({ (child).clone() } == { parent.with(|__s| __s.left.clone()) }) {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.right.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_left_13((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            if ({ __cpp2rust_tree_is_black_16(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_16(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_16(sibling.with(|__s| __s.right.clone())) }) {
                field!(sibling.with(|__s| __s.left.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_right_14((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.right.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_left_13((header).clone(), (parent).clone()) });
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.left.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_right_14((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            if ({ __cpp2rust_tree_is_black_16(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_16(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_16(sibling.with(|__s| __s.left.clone())) }) {
                field!(sibling.with(|__s| __s.right.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_left_13((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.left.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_right_14((header).clone(), (parent).clone()) });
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Key>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Key>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_10(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_10(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Key>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<Key>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_10(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_10(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Key>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_18(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_19(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_20(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_21(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_Key_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Key>, Value<i32>)>,
}
impl std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_Key_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_5 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_10 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_47 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ , last : std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_19 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_19 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_21 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_::constructor_3_1(__tmp_2.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::erase_46 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>) ), |range| ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::equal_range_62 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::erase_47 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__find_81_struct_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__lower_bound_79_struct_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__upper_bound_80_struct_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_62 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>) > , key: LvalueRef<Const<Key >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::upper_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_17 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_20 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__new_75_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Key >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_11 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_15 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ = ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_6, ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__new_75_const_struct_std_pair_const_struct_Key__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_struct_Key_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Key >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_struct_Key ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Key >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_struct_Key__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Key>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_struct_Key__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Key>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__lower_bound_79_struct_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_Key__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_Key_,
}
impl std_map_Key__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ , }
impl Upcast<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_> for std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ {  fn upcast(__p: Ptr< std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ > ) -> Ptr< std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___> for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_ > ) -> Ptr< std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___>(offset_of_field!(std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___, __base))) } }
impl std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<Key>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(((*((*temporary!(__tmp_8, ( { std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<Key>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(((*((*temporary!(__tmp_10, ( { std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn at_5(this: LvalueRef<Self>, key: LvalueRef<Const<Key>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        let position: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::find_54 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
                }),
            ));
        if {
            temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , )
                        })
                    ))
                );
                operator_eq_18(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            })
        } {
            std::process::abort();
        }
        return LvalueRef::bind(
            (*({
                std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::operator_arrow(
                    LvalueRef::bind(position.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .as_pointer(),
        );
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<Key>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::__try_emplace_12_const_struct_Key_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<Key>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::__try_emplace_12_struct_Key ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_struct_Key_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<Key>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_12: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_12 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__new_75_struct_std___cpp2rust_mapped_const_struct_Key_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_struct_Key(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<Key>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_13: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_13 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::__new_75_struct_std___cpp2rust_mapped_struct_Key ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
libcc2rs::shared_static!(
    pub static copies_22: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static moves_23: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static made_24: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Key {
    #[offset(0)]
    pub k: i32,
}
impl Key {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Key>>) {
        let o = o.const_cast();
        field!(this, k).write(o.with(|__s| __s.k));
        (*copies_22.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Key>) {
        let o = o.as_pointer();
        field!(this, k).write(o.with(|__s| __s.k));
        (*moves_23.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Key>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.k) } < { o.with(|__s| __s.k) });
    }
}
pub fn make_key_25(__return: Ptr<Key>, mut k: i32) {
    (*made_24.with(Value::clone).borrow_mut()).prefix_inc();
    Key::constructor_1(__return.clone(), k);
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = true;
    object!(
        m,
        std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::constructor_1()
    );
    object!(a, Key::constructor_1(1));
    object!(b, Key::constructor_1(2));
    object!(c, Key::constructor_1(3));
    ({
        std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::operator_index_3(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(a.as_pointer()),
        )
    })
    .as_pointer()
    .write(10);
    ok = { ((ok as i32) & ((copies_22.with(|rc| *rc.borrow()) == 1) as i32)) != 0 };
    ({
        std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::operator_index_3(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
        )
    })
    .as_pointer()
    .write(20);
    ok = { ((ok as i32) & ((copies_22.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    ({
        std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::operator_index_3(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(a.as_pointer()),
        )
    })
    .as_pointer()
    .write(11);
    ok = { ((ok as i32) & ((copies_22.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    {
        temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ( ( ok as i32 ) & ( ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::find_54 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( a .as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow()) == 11 ) ) as i32 ) ) != 0
        }
    };
    ok = {
        ((ok as i32)
            & (((({
                std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::at_5(
                    LvalueRef::bind(m.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .as_pointer()
            .read())
                == 20) as i32))
            != 0
    };
    ok = { ((ok as i32) & ((copies_22.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    {
        temporary!(__tmp_15: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_15, ( { make_key_25 ( __tmp_15.as_pointer() , 4 , ) } ) ); std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) ).as_pointer() .write( 40 )
    };
    {
        temporary!(__tmp_16: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_16, ( { make_key_25 ( __tmp_16.as_pointer() , 4 , ) } ) ); std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) ).as_pointer() .write( 41 )
    };
    ok = {
        ((ok as i32)
            & (((made_24.with(|rc| *rc.borrow()) == 2)
                && (moves_23.with(|rc| *rc.borrow()) == 1)
                && (copies_22.with(|rc| *rc.borrow()) == 2)) as i32))
            != 0
    };
    ({
        std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::operator_index_4(
            LvalueRef::bind(m.as_pointer()),
            RvalueRef::bind(c.as_pointer()),
        )
    })
    .as_pointer()
    .write(30);
    ({
        std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::operator_index_4(
            LvalueRef::bind(m.as_pointer()),
            RvalueRef::bind(c.as_pointer()),
        )
    })
    .as_pointer()
    .write(31);
    ok = {
        ((ok as i32)
            & (((moves_23.with(|rc| *rc.borrow()) == 2)
                && (copies_22.with(|rc| *rc.borrow()) == 2)
                && ({ (*c.borrow()).k } == 3)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((({
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }) == 4_usize) as i32))
            != 0
    };
    {
        temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (( { std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( { (( * ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0 .as_pointer()  } ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + 1 )
        }
    };
    ok = {
        ( ( ok as i32 ) & ( ( ( ( copies_22 .with(|rc| *rc.borrow()) == 2 ) ) && ( ( ((( { std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( a .as_pointer() ) , ) } ) ).as_pointer().read()) == 12 ) ) ) as i32 ) ) != 0
    };
    let mut first: Ptr<Key> = {
        temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ( (( * ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0 .as_pointer() )
    };
    {
        temporary!(__tmp_19: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_19, Key::constructor_1(__tmp_19.as_pointer(), 0 ) ); std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , ) } ) ).as_pointer() .write( 0 )
    };
    ok = { ((ok as i32) & ((moves_23.with(|rc| *rc.borrow()) == 3) as i32)) != 0 };
    {
        temporary!(__tmp_20: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (({
                    ( (( * ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::find_54 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( a .as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0 .as_pointer() )
                } == { (first).clone() }) as i32))
                != 0
        }
    };
    object!(
        n,
        std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___::constructor_3(
            LvalueRef::bind(m.as_pointer())
        )
    );
    ok = { ((ok as i32) & ((copies_22.with(|rc| *rc.borrow()) == (2 + 5)) as i32)) != 0 };
    ok = {
        ( ( ok as i32 ) & ( ( ( ( ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::size ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , ) } ) == 5_usize ) ) && ( ( ((( { std_map_Key__int__std_less_Key___std_allocator_std_pair_const_Key__int___ :: operator_index_3 ( LvalueRef::bind(n .as_pointer() ) , LvalueRef ::bind ( a .as_pointer() ) , ) } ) ).as_pointer().read()) == 12 ) ) ) as i32 ) ) != 0
    };
    {
        temporary!(__tmp_21: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::erase_46 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::find_54 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( a .as_pointer() ) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , )
        })
    };
    ok = {
        ((ok as i32)
            & ((({
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::erase_48 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( b .as_pointer() ) , )
            }) == 1_usize) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((({
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::erase_48 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( b .as_pointer() ) , )
            }) == 0_usize) as i32))
            != 0
    };
    {
        temporary!(__tmp_22: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((({
                    std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::erase_48 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( { (( * ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0 .as_pointer()  } ) , )
                }) == 1_usize) as i32))
                != 0
        }
    };
    ok = {
        ((ok as i32)
            & (((copies_22.with(|rc| *rc.borrow()) == 7) && (moves_23.with(|rc| *rc.borrow()) == 3))
                as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((({
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }) == 2_usize)
                && (({
                    std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::size ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , )
                }) == 5_usize)) as i32))
            != 0
    };
    let mut sum: i32 = 0;
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___std_allocator_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while ({
            operator_ne_20(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let entry: Ptr<(Value<Key>, Value<i32>)> = ({
                    std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                sum += ({ { (*(*entry.upgrade().deref()).0.borrow()).k } } * {
                    (*(*entry.upgrade().deref()).1.borrow())
                });
            }
            std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    ok = { ((ok as i32) & ((sum == ((3 * 31) + (4 * 41))) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & (((copies_22.with(|rc| *rc.borrow()) == 7) && (moves_23.with(|rc| *rc.borrow()) == 3))
                as i32))
            != 0
    };
    printf!(
        b"%d %d %d\n",
        copies_22.with(|rc| *rc.borrow()),
        moves_23.with(|rc| *rc.borrow()),
        made_24.with(|rc| *rc.borrow())
    );
    return if ok { 0 } else { 1 };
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type IndirectionResult = LvalueRef<(Value<Key>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Key>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Key::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Key::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<Key>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<Key>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Key::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_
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
    let _ = copies_22.with(|_| ());
    let _ = moves_23.with(|_| ());
    let _ = made_24.with(|_| ());
}
