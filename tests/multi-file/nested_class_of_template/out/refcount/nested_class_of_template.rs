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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true__
{
    type DifferenceType = i64;
    type ValueType = (Value<i32>, Value<u64>);
    type Pointer = Ptr<(Value<i32>, Value<u64>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u64>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
    args: RvalueRef<(Value<i32>, Value<u64>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_int__unsigned_long__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_int__unsigned_long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_int__unsigned_long__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<u64>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_int__unsigned_long__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_int__unsigned_long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_int__unsigned_long__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<u64>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<u64>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<u64>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<u64>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u64>)>>>,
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
pub struct std_less_std_pair_int__unsigned_long__ {}
impl std_less_std_pair_int__unsigned_long__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(Value<i32>, Value<u64>)>>,
        b: LvalueRef<Const<(Value<i32>, Value<u64>)>>,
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
pub struct std___cpp2rust_key_of_set_std_pair_int__unsigned_long__ {}
impl std___cpp2rust_key_of_set_std_pair_int__unsigned_long__ {
    pub fn key(
        value: LvalueRef<Const<(Value<i32>, Value<u64>)>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<u64>)>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<u64>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<u64>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__unsigned_long__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<u64>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<u64>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { position : <std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<u64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<u64>)>>) {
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
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<i32>, Value<u64>),
}
pub fn __cpp2rust_tree_next_9(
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
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_11(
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
                    __cpp2rust_tree_rotate_left_12((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_13((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_13((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_12((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<u64>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_int__unsigned_long__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_9(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_9(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u64>);
    type Pointer = Ptr<(Value<i32>, Value<u64>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u64>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_eq_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__unsigned_long__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<u64>)>,
}
impl std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_pair_int__unsigned_long__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<u64>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__new_77_struct_std_pair_int__unsigned_long_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<(Value<i32>, Value<u64>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__lower_bound_81_struct_std_pair_int__unsigned_long_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__unsigned_long__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   ) } { 'for_body: {   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__new_77_struct_std_pair_int__unsigned_long_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<(Value<i32>, Value<u64>) >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__unsigned_long__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<u64>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__unsigned_long__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_14 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__unsigned_long__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ =   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__unsigned_long__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this = this.as_pointer(); { return { temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_1,   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__unsigned_long__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__new_77_const_struct_std_pair_int__unsigned_long__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__unsigned_long__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std_pair_int__unsigned_long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<u64>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_int__unsigned_long__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_int__unsigned_long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<u64>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_int__unsigned_long__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_std_pair_int__unsigned_long_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<u64>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ , }
impl std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct List_int__Node {
    #[offset(0)]
    pub key: i32,
    #[offset(8)]
    #[byte_size(8)]
    next_: Ptr<List_int__Node>,
}
impl List_int__Node {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct List_int_ {
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<List_int__Node>,
}
impl List_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for List_int_ {
    fn default() -> Self {
        {
            List_int_ {
                head_: Ptr::<List_int__Node>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Table {
    #[offset(0)]
    #[byte_size(8)]
    pub list: List_int_,
}
impl Table {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Table {
    fn default() -> Self {
        {
            Table {
                list: <List_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Edit { #[offset(0)] #[byte_size(24)] pub gone : std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ , #[offset(24)] #[byte_size(24)] pub moved : CxxVector<(Value<i32>, Value<u64>)> , }
impl Edit {
    pub fn remove(this: LvalueRef<Self>, level: i32, file: u64) {
        let this = this.as_pointer();
        let level: Value<i32> = Rc::new(RefCell::new(level));
        let file: Value<u64> = Rc::new(RefCell::new(file));
        {
            temporary!(__tmp_2: Value<(Value<i32>, Value<u64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(
                    Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    let __object = field_ptr!(field_ptr!(this, gone), __base);
                    temporary!(__tmp_2, {
                        make_pair_16(
                            __tmp_2.as_pointer(),
                            LvalueRef::bind(level.as_pointer()),
                            LvalueRef::bind(file.as_pointer()),
                        )
                    });
                    std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::insert_38 ( LvalueRef::bind(__object) , __v.as_pointer() , RvalueRef ::bind ( __tmp_2.as_pointer() ) , )
                };
            }
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Edit>>) {
        let _a0 = _a0.const_cast();
        std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___::constructor_3(field_ptr!(this, gone), LvalueRef::bind(field_ptr!(_a0 , gone) )) ;
        CxxVector::construct(
            field_ptr!(this, moved),
            ((field_ptr!(_a0, moved)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Edit>) {
        let _a0 = _a0.as_pointer();
        std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___::constructor_4(field_ptr!(this, gone), RvalueRef::bind(field_ptr!(_a0 , gone) )) ;
        CxxVector::construct(
            field_ptr!(this, moved),
            ((field_ptr!(_a0, moved)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___::constructor_1(field_ptr!(this, gone)) ;
        CxxVector::construct(field_ptr!(this, moved), ());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<Table> = Rc::new(RefCell::new(<Table>::default()));
    {
        Table::add(LvalueRef::bind(t.as_pointer()), 3)
    };
    {
        Table::add(LvalueRef::bind(t.as_pointer()), 4)
    };
    printf!(b"%d\n", { Table::sum(LvalueRef::bind(t.as_pointer()),) });
    object!(e, Edit::constructor_1());
    {
        Edit::remove(LvalueRef::bind(e.as_pointer()), 1, 2_u64)
    };
    {
        Edit::remove(LvalueRef::bind(e.as_pointer()), 1, 2_u64)
    };
    {
        Edit::move_(LvalueRef::bind(e.as_pointer()), 4, 5_u64)
    };
    printf!(
        b"%zu %d\n",
        {
            std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(e .as_pointer() , gone) , __base) ) , )
        },
        *(*({ ((*e.borrow()).moved).element(0_usize) })
            .upgrade()
            .deref())
        .0
        .borrow()
    );
    {
        Edit::clear(LvalueRef::bind(e.as_pointer()))
    };
    printf!(b"%zu\n", {
        std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(e .as_pointer() , gone) , __base) ) , )
    });
    0
}
pub fn make_pair_16(__return: Ptr<(Value<i32>, Value<u64>)>, x: LvalueRef<i32>, y: LvalueRef<u64>) {
    let x = x.as_pointer();
    let y = y.as_pointer();
    {
        __return.write((
            Rc::new(RefCell::new(x.read())),
            Rc::new(RefCell::new(y.read())),
        ));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<u64>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<u64>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {}
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {}
impl List_int__Node {
    pub fn constructor_1(this: Ptr<Self>, k: LvalueRef<Const<i32>>) {
        let k = k.const_cast();
        field!(this, key).write(k.read());
        field!(this, next_).write(Ptr::<List_int__Node>::null());
    }
    pub fn get(this: LvalueRef<Self>) -> Ptr<List_int__Node> {
        let this = this.as_pointer();
        return field!(this, next_).cloned();
    }
    pub fn set(this: LvalueRef<Self>, mut n: Ptr<List_int__Node>) {
        let this = this.as_pointer();
        field!(this, next_).write((n).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct List_int__Iter {
    #[offset(0)]
    #[byte_size(8)]
    list_: Ptr<List_int_>,
    #[offset(8)]
    #[byte_size(8)]
    node_: Ptr<List_int__Node>,
}
impl List_int__Iter {
    pub fn constructor_1(this: Ptr<Self>, mut l: Ptr<List_int_>) {
        field!(this, list_).write((l).clone());
        field!(this, node_).write(field!(l, head_).cloned());
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, node_).cloned()).is_null());
    }
    pub fn next(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let __rhs = { List_int__Node::get(LvalueRef::bind(field!(this, node_).cloned())) };
        field!(this, node_).write(__rhs);
    }
    pub fn key(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(field!(this, node_).cloned(), key));
    }
}
impl List_int_ {
    pub fn add(this: LvalueRef<Self>, k: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let k = k.const_cast();
        let __rhs = {
            List_int_::make(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((k).clone()),
                field!(this, head_).cloned(),
            )
        };
        field!(this, head_).write(__rhs);
    }
    fn make(
        this: LvalueRef<Self>,
        k: LvalueRef<Const<i32>>,
        mut n: Ptr<List_int__Node>,
    ) -> Ptr<List_int__Node> {
        let this = this.as_pointer();
        let k = k.const_cast();
        let mut r: Ptr<List_int__Node> = {
            let __p = Ptr::alloc(<List_int__Node as ZeroInitialization>::zero_init());
            List_int__Node::constructor_1(__p.clone(), LvalueRef::bind((k).clone()));
            __p
        };
        {
            List_int__Node::set(LvalueRef::bind((r).clone()), (n).clone())
        };
        return r;
    }
}
impl Table {
    pub fn add(this: LvalueRef<Self>, i: i32) {
        let this = this.as_pointer();
        let i: Value<i32> = Rc::new(RefCell::new(i));
        {
            List_int_::add(
                LvalueRef::bind(field_ptr!(this, list)),
                LvalueRef::bind(i.as_pointer()),
            )
        };
    }
}
impl Table {
    pub fn sum(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut s: i32 = 0;
        {
            object!(it, List_int__Iter::constructor_1(field_ptr!(this, list)));
            'loop_: while { List_int__Iter::ok(LvalueRef::bind(it.as_pointer())) } {
                'for_body: {
                    s = (s * 10)
                        + (({ List_int__Iter::key(LvalueRef::bind(it.as_pointer())) })
                            .const_cast()
                            .read());
                }
                ({ List_int__Iter::next(LvalueRef::bind(it.as_pointer())) });
            }
        }
        return s;
    }
}
impl Edit {
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind(field_ptr!(field_ptr!(this , gone) , __base) ) , )
        };
    }
}
impl Edit {
    pub fn move_(this: LvalueRef<Self>, mut level: i32, mut n: u64) {
        let this = this.as_pointer();
        let l: Value<i32> = Rc::new(RefCell::new(level));
        let m: Value<u64> = Rc::new(RefCell::new(n));
        {
            temporary!(__tmp_0: Value<(Value<i32>, Value<u64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(this, moved)).bind_lvalue(),
                (temporary!(__tmp_0, {
                    make_pair_16(
                        __tmp_0.as_pointer(),
                        LvalueRef::bind(l.as_pointer()),
                        LvalueRef::bind(m.as_pointer()),
                    )
                }))
                .bind_rvalue(),
            )
        };
        {
            temporary!(__tmp_1: Value<(Value<i32>, Value<u64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(
                    Value<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    let __object = field_ptr!(field_ptr!(this, gone), __base);
                    temporary!(__tmp_1, {
                        make_pair_16(
                            __tmp_1.as_pointer(),
                            LvalueRef::bind(l.as_pointer()),
                            LvalueRef::bind(m.as_pointer()),
                        )
                    });
                    std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::insert_38 ( LvalueRef::bind(__object) , __v.as_pointer() , RvalueRef ::bind ( __tmp_1.as_pointer() ) , )
                };
            }
        };
    }
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
