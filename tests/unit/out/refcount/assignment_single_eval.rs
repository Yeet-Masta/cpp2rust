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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<u32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<u32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    args: RvalueRef<(Value<i32>, Value<u32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<u32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<u32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<u32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<u32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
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
        return { a.read() } < { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__unsigned_int_ {}
impl std___cpp2rust_key_of_map_int__unsigned_int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<u32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<u32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<u32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<u32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<u32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<u32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<u32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_u32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<u32>),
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<u32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<u32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_9(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_9(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<u32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<u32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_77_struct_std_pair_const_int__unsigned_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_14 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ =   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_77_const_struct_std_pair_const_int__unsigned_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return   { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_int__unsigned_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<u32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__unsigned_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<u32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__unsigned_int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__unsigned_int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ , }
impl std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<u32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( *( *temporary!(__tmp_4,   { std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::try_emplace_10 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_10(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        {
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::__try_emplace_18_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        };
        return;
    }
    fn __try_emplace_18_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = {
            std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        };
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_77_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
        return;
    }
}
pub fn test_16() {
    let mut a: [u32; 3] = [10_u32, 20_u32, 30_u32];
    let mut i: i32 = 0;
    {
        match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_6, __tmp_7) => {
                (*__tmp_7) = (*__tmp_7).wrapping_add(__tmp_6);
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        i,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    i = 0;
    let mut sum: u32 = {
        match ({ 2_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_8, __tmp_9) => {
                (*__tmp_9) = (*__tmp_9).wrapping_add(__tmp_8);
                *__tmp_9
            }
        }
    };
    printf!(
        b"compound %d %d %d %d\n",
        i,
        sum as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    i = 0;
    let mut assigned: u32 = {
        match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_10, __tmp_11) => {
                (*__tmp_11) = __tmp_10;
                *__tmp_11
            }
        }
    };
    printf!(
        b"simple %d %d %d %d\n",
        i,
        assigned as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    let mut plain: u32 = 10_u32;
    plain = { (plain).wrapping_add(5_u32) };
    let mut plain_result: u32 = {
        plain = { (plain).wrapping_add(2_u32) };
        plain
    };
    printf!(b"plain %d %d\n", plain_result as i32, plain as i32);
    i = 0;
    {
        let __tmp_12 = {
            i = 1;
            5_u32
        };
        a[(i) as usize] = { a[(i) as usize].wrapping_add(__tmp_12) }
    };
    printf!(
        b"rhs target %d %d %d\n",
        i,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    a[(0) as usize] = 0_u32;
    let mut selected: u32 = {
        match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_13, __tmp_14) => {
                (*__tmp_14) = (*__tmp_14).wrapping_add(__tmp_13);
                *__tmp_14
            }
        }
    };
    printf!(
        b"self compound %d %d %d\n",
        selected as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    a[(0) as usize] = 0_u32;
    selected = {
        match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_15, __tmp_16) => {
                (*__tmp_16) = __tmp_15;
                *__tmp_16
            }
        }
    };
    printf!(
        b"self simple %d %d %d\n",
        selected as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
}
pub fn test_17() {
    let mut a: [i16; 3] = [10_i16, 20_i16, 30_i16];
    let mut i: i32 = 0;
    {
        match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_17, __tmp_18) => {
                (*__tmp_18) = (((*__tmp_18) as i32) + __tmp_17) as i16;
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        i,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    i = 0;
    let mut sum: i16 = {
        match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_19, __tmp_20) => {
                (*__tmp_20) = (((*__tmp_20) as i32) + __tmp_19) as i16;
                *__tmp_20
            }
        }
    };
    printf!(
        b"compound %d %d %d %d\n",
        i,
        sum as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    i = 0;
    let mut assigned: i16 = {
        match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_21, __tmp_22) => {
                (*__tmp_22) = __tmp_21;
                *__tmp_22
            }
        }
    };
    printf!(
        b"simple %d %d %d %d\n",
        i,
        assigned as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    let mut plain: i16 = 10_i16;
    plain = { ((plain as i32) + 5) as i16 };
    let mut plain_result: i16 = {
        plain = { ((plain as i32) + 2) as i16 };
        plain
    };
    printf!(b"plain %d %d\n", plain_result as i32, plain as i32);
    i = 0;
    {
        let __tmp_23 = {
            i = 1;
            5_i16
        } as i32;
        a[(i) as usize] = { ((a[(i) as usize] as i32) + __tmp_23) as i16 }
    };
    printf!(
        b"rhs target %d %d %d\n",
        i,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    a[(0) as usize] = 0_i16;
    let mut selected: i16 = {
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_24, __tmp_25) => {
                (*__tmp_25) = (((*__tmp_25) as i32) + __tmp_24) as i16;
                *__tmp_25
            }
        }
    };
    printf!(
        b"self compound %d %d %d\n",
        selected as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
    a[(0) as usize] = 0_i16;
    selected = {
        match ({ 1_i16 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_26, __tmp_27) => {
                (*__tmp_27) = __tmp_26;
                *__tmp_27
            }
        }
    };
    printf!(
        b"self simple %d %d %d\n",
        selected as i32,
        a[(0) as usize] as i32,
        a[(1) as usize] as i32
    );
}
pub fn test_18() {
    let mut a: [i32; 3] = [10, 20, 30];
    let mut i: i32 = 0;
    a[(i.postfix_inc()) as usize] += 5;
    printf!(b"void %d %d %d\n", i, a[(0) as usize], a[(1) as usize]);
    i = 0;
    let mut sum: i32 = {
        match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_28, __tmp_29) => {
                (*__tmp_29) = (*__tmp_29) + __tmp_28;
                *__tmp_29
            }
        }
    };
    printf!(
        b"compound %d %d %d %d\n",
        i,
        sum,
        a[(0) as usize],
        a[(1) as usize]
    );
    i = 0;
    let mut assigned: i32 = {
        match ({ 99 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_30, __tmp_31) => {
                (*__tmp_31) = __tmp_30;
                *__tmp_31
            }
        }
    };
    printf!(
        b"simple %d %d %d %d\n",
        i,
        assigned,
        a[(0) as usize],
        a[(1) as usize]
    );
    let mut plain: i32 = 10;
    plain += 5;
    let mut plain_result: i32 = {
        plain += 2;
        plain
    };
    printf!(b"plain %d %d\n", plain_result, plain);
    i = 0;
    let __rhs = {
        i = 1;
        5
    };
    a[(i) as usize] += __rhs;
    printf!(
        b"rhs target %d %d %d\n",
        i,
        a[(0) as usize],
        a[(1) as usize]
    );
    a[(0) as usize] = 0;
    let mut selected: i32 = {
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_32, __tmp_33) => {
                (*__tmp_33) = (*__tmp_33) + __tmp_32;
                *__tmp_33
            }
        }
    };
    printf!(
        b"self compound %d %d %d\n",
        selected,
        a[(0) as usize],
        a[(1) as usize]
    );
    a[(0) as usize] = 0;
    selected = {
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_34, __tmp_35) => {
                (*__tmp_35) = __tmp_34;
                *__tmp_35
            }
        }
    };
    printf!(
        b"self simple %d %d %d\n",
        selected,
        a[(0) as usize],
        a[(1) as usize]
    );
}
pub fn test_comma_19() {
    let x: Value<u32> = Rc::new(RefCell::new(10_u32));
    let mut i: i32 = 0;
    {
        match ({ 5_u32 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_36, __tmp_37) => __tmp_37.with_mut(|__tmp_37| {
                (*__tmp_37) = (*__tmp_37).wrapping_add(__tmp_36);
            }),
        }
    };
    printf!(b"direct void %d %d\n", i, (*x.borrow()) as i32);
    let mut result: u32 = {
        match ({ 2_u32 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_38, __tmp_39) => __tmp_39.with_mut(|__tmp_39| {
                (*__tmp_39) = (*__tmp_39).wrapping_add(__tmp_38);
                *__tmp_39
            }),
        }
    };
    printf!(
        b"direct compound %d %d %d\n",
        i,
        result as i32,
        (*x.borrow()) as i32
    );
    result = {
        match ({ 99_u32 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_40, __tmp_41) => __tmp_41.with_mut(|__tmp_41| {
                (*__tmp_41) = __tmp_40;
                *__tmp_41
            }),
        }
    };
    printf!(
        b"direct simple %d %d %d\n",
        i,
        result as i32,
        (*x.borrow()) as i32
    );
    let mut p: Ptr<u32> = x.as_pointer();
    {
        match ({ 5_u32 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_42, __tmp_43) => __tmp_43.with_mut(|__tmp_43| {
                (*__tmp_43) = (*__tmp_43).wrapping_add(__tmp_42);
            }),
        }
    };
    printf!(b"indirect void %d %d\n", i, (p.read()) as i32);
    result = {
        match ({ 2_u32 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_44, __tmp_45) => __tmp_45.with_mut(|__tmp_45| {
                (*__tmp_45) = (*__tmp_45).wrapping_add(__tmp_44);
                *__tmp_45
            }),
        }
    };
    printf!(
        b"indirect compound %d %d %d\n",
        i,
        result as i32,
        (p.read()) as i32
    );
    result = {
        match ({ 99_u32 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_46, __tmp_47) => __tmp_47.with_mut(|__tmp_47| {
                (*__tmp_47) = __tmp_46;
                *__tmp_47
            }),
        }
    };
    printf!(
        b"indirect simple %d %d %d\n",
        i,
        result as i32,
        (p.read()) as i32
    );
}
pub fn test_comma_20() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mut i: i32 = 0;
    {
        match ({ 5 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_48, __tmp_49) => __tmp_49.with_mut(|__tmp_49| {
                (*__tmp_49) = (((*__tmp_49) as i32) + __tmp_48) as i16;
            }),
        }
    };
    printf!(b"direct void %d %d\n", i, (*x.borrow()) as i32);
    let mut result: i16 = {
        match ({ 2 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_50, __tmp_51) => __tmp_51.with_mut(|__tmp_51| {
                (*__tmp_51) = (((*__tmp_51) as i32) + __tmp_50) as i16;
                *__tmp_51
            }),
        }
    };
    printf!(
        b"direct compound %d %d %d\n",
        i,
        result as i32,
        (*x.borrow()) as i32
    );
    result = {
        match ({ 99_i16 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_52, __tmp_53) => __tmp_53.with_mut(|__tmp_53| {
                (*__tmp_53) = __tmp_52;
                *__tmp_53
            }),
        }
    };
    printf!(
        b"direct simple %d %d %d\n",
        i,
        result as i32,
        (*x.borrow()) as i32
    );
    let mut p: Ptr<i16> = x.as_pointer();
    {
        match ({ 5 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_54, __tmp_55) => __tmp_55.with_mut(|__tmp_55| {
                (*__tmp_55) = (((*__tmp_55) as i32) + __tmp_54) as i16;
            }),
        }
    };
    printf!(b"indirect void %d %d\n", i, (p.read()) as i32);
    result = {
        match ({ 2 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_56, __tmp_57) => __tmp_57.with_mut(|__tmp_57| {
                (*__tmp_57) = (((*__tmp_57) as i32) + __tmp_56) as i16;
                *__tmp_57
            }),
        }
    };
    printf!(
        b"indirect compound %d %d %d\n",
        i,
        result as i32,
        (p.read()) as i32
    );
    result = {
        match ({ 99_i16 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_58, __tmp_59) => __tmp_59.with_mut(|__tmp_59| {
                (*__tmp_59) = __tmp_58;
                *__tmp_59
            }),
        }
    };
    printf!(
        b"indirect simple %d %d %d\n",
        i,
        result as i32,
        (p.read()) as i32
    );
}
pub fn test_reference_members_21() {
    let index: Value<u32> = Rc::new(RefCell::new(0_u32));
    let other: Value<u32> = Rc::new(RefCell::new(77_u32));
    let mut a: [Slot_22; 2] = [
        Slot_22 {
            value: index.as_pointer(),
        },
        Slot_22 {
            value: other.as_pointer(),
        },
    ];
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write({ (a[(*index.borrow()) as usize].value.read()).wrapping_add(1_u32) })
    };
    printf!(
        b"reference void %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32
    );
    (*index.borrow_mut()) = 0_u32;
    let mut result: u32 = {
        match ({ 1_u32 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_60, __tmp_61) => __tmp_61.with_mut(|__tmp_61| {
                (*__tmp_61) = (*__tmp_61).wrapping_add(__tmp_60);
                *__tmp_61
            }),
        }
    };
    printf!(
        b"reference compound %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_u32;
    result = {
        match ({ 1_u32 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_62, __tmp_63) => __tmp_63.with_mut(|__tmp_63| {
                (*__tmp_63) = __tmp_62;
                *__tmp_63
            }),
        }
    };
    printf!(
        b"reference simple %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_u32;
    result = {
        match ({ 1_u32 }, {
            (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone()
        }) {
            (__tmp_64, __tmp_65) => __tmp_65.with_mut(|__tmp_65| {
                (*__tmp_65) = (*__tmp_65).wrapping_add(__tmp_64);
                *__tmp_65
            }),
        }
    };
    printf!(
        b"reference effect %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_u32;
    result = {
        match (
            {
                {
                    (*index.borrow_mut()) = 1_u32;
                    2_u32
                }
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_66, __tmp_67) => __tmp_67.with_mut(|__tmp_67| {
                (*__tmp_67) = (*__tmp_67).wrapping_add(__tmp_66);
                *__tmp_67
            }),
        }
    };
    printf!(
        b"reference rhs %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_u32;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1_u32)
    };
    printf!(
        b"reference void simple %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32
    );
}
pub fn test_reference_members_23() {
    let index: Value<i16> = Rc::new(RefCell::new(0_i16));
    let other: Value<i16> = Rc::new(RefCell::new(77_i16));
    let mut a: [Slot_24; 2] = [
        Slot_24 {
            value: index.as_pointer(),
        },
        Slot_24 {
            value: other.as_pointer(),
        },
    ];
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write({ (((a[(*index.borrow()) as usize].value.read()) as i32) + 1) as i16 })
    };
    printf!(
        b"reference void %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32
    );
    (*index.borrow_mut()) = 0_i16;
    let mut result: i16 = {
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_68, __tmp_69) => __tmp_69.with_mut(|__tmp_69| {
                (*__tmp_69) = (((*__tmp_69) as i32) + __tmp_68) as i16;
                *__tmp_69
            }),
        }
    };
    printf!(
        b"reference compound %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_i16;
    result = {
        match ({ 1_i16 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_70, __tmp_71) => __tmp_71.with_mut(|__tmp_71| {
                (*__tmp_71) = __tmp_70;
                *__tmp_71
            }),
        }
    };
    printf!(
        b"reference simple %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_i16;
    result = {
        match ({ 1 }, {
            (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone()
        }) {
            (__tmp_72, __tmp_73) => __tmp_73.with_mut(|__tmp_73| {
                (*__tmp_73) = (((*__tmp_73) as i32) + __tmp_72) as i16;
                *__tmp_73
            }),
        }
    };
    printf!(
        b"reference effect %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_i16;
    result = {
        match (
            {
                ({
                    (*index.borrow_mut()) = 1_i16;
                    2_i16
                } as i32)
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_74, __tmp_75) => __tmp_75.with_mut(|__tmp_75| {
                (*__tmp_75) = (((*__tmp_75) as i32) + __tmp_74) as i16;
                *__tmp_75
            }),
        }
    };
    printf!(
        b"reference rhs %d %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32,
        result as i32
    );
    (*index.borrow_mut()) = 0_i16;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1_i16)
    };
    printf!(
        b"reference void simple %d %d\n",
        (*index.borrow()) as i32,
        (*other.borrow()) as i32
    );
}
pub fn test_reference_members_25() {
    let index: Value<i32> = Rc::new(RefCell::new(0));
    let other: Value<i32> = Rc::new(RefCell::new(77));
    let mut a: [Slot_26; 2] = [
        Slot_26 {
            value: index.as_pointer(),
        },
        Slot_26 {
            value: other.as_pointer(),
        },
    ];
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.with_mut(|__v| *__v = *__v + 1)
    };
    printf!(b"reference void %d %d\n", *index.borrow(), *other.borrow());
    (*index.borrow_mut()) = 0;
    let mut result: i32 = {
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_76, __tmp_77) => __tmp_77.with_mut(|__tmp_77| {
                (*__tmp_77) = (*__tmp_77) + __tmp_76;
                *__tmp_77
            }),
        }
    };
    printf!(
        b"reference compound %d %d %d\n",
        *index.borrow(),
        *other.borrow(),
        result
    );
    (*index.borrow_mut()) = 0;
    result = {
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_78, __tmp_79) => __tmp_79.with_mut(|__tmp_79| {
                (*__tmp_79) = __tmp_78;
                *__tmp_79
            }),
        }
    };
    printf!(
        b"reference simple %d %d %d\n",
        *index.borrow(),
        *other.borrow(),
        result
    );
    (*index.borrow_mut()) = 0;
    result = {
        match ({ 1 }, {
            (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone()
        }) {
            (__tmp_80, __tmp_81) => __tmp_81.with_mut(|__tmp_81| {
                (*__tmp_81) = (*__tmp_81) + __tmp_80;
                *__tmp_81
            }),
        }
    };
    printf!(
        b"reference effect %d %d %d\n",
        *index.borrow(),
        *other.borrow(),
        result
    );
    (*index.borrow_mut()) = 0;
    result = {
        match (
            {
                {
                    (*index.borrow_mut()) = 1;
                    2
                }
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_82, __tmp_83) => __tmp_83.with_mut(|__tmp_83| {
                (*__tmp_83) = (*__tmp_83) + __tmp_82;
                *__tmp_83
            }),
        }
    };
    printf!(
        b"reference rhs %d %d %d\n",
        *index.borrow(),
        *other.borrow(),
        result
    );
    (*index.borrow_mut()) = 0;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1)
    };
    printf!(
        b"reference void simple %d %d\n",
        *index.borrow(),
        *other.borrow()
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_22 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<u32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_24 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i16>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_26 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
pub fn test_pointer_elements_27() {
    let index: Value<i32> = Rc::new(RefCell::new(0));
    let mut ptrs: [Ptr<i32>; 2] = [index.as_pointer(), index.as_pointer()];
    {
        let __place = &ptrs[(*index.borrow()) as usize];
        __place.write(1)
    };
    {
        let __place = &ptrs[(*index.borrow()) as usize];
        __place.with_mut(|__v| *__v = *__v - 1)
    };
    let mut result: i32 = {
        match ({ 1 }, { (ptrs[(*index.borrow()) as usize]).clone() }) {
            (__tmp_84, __tmp_85) => __tmp_85.with_mut(|__tmp_85| {
                (*__tmp_85) = __tmp_84;
                *__tmp_85
            }),
        }
    };
    printf!(b"pointer elements %d %d\n", *index.borrow(), result);
    let mut self_: Ptr<i32> = index.as_pointer();
    elem!(self_, { (*index.borrow()) - 1 }).write(0);
    {
        elem!(self_, { *index.borrow() }).with_mut(|__v| *__v = *__v + 2)
    };
    let holder: Value<Holder_28> = Rc::new(RefCell::new(Holder_28 {
        p: (index.as_pointer()),
    }));
    let mut h: Ptr<Holder_28> = holder.as_pointer();
    elem!(field!(h, p).cloned(), { (*index.borrow()) - 2 }).write(3);
    printf!(b"pointer offsets %d\n", *index.borrow());
    {
        let __place = &ptrs[((*index.borrow()) - 3) as usize];
        __place.with_mut(|__v| {
            __v.prefix_inc();
        })
    };
    {
        let __place = &ptrs[((*index.borrow()) - 4) as usize];
        __place.with_mut(|__v| __v.postfix_inc())
    };
    elem!(self_, { (*index.borrow()) - 5 }).with_mut(|__v| __v.postfix_dec());
    let mut value: i32 =
        elem!(self_, { (*index.borrow()) - 4 }).with_mut(|__v| __v.prefix_inc().clone());
    printf!(b"pointer increments %d %d\n", *index.borrow(), value);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder_28 {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
pub fn test_reference_pointer_29() {
    let p: Value<Ptr<Node_30>> = Rc::new(RefCell::new(Ptr::<Node_30>::null()));
    let q: Value<Ptr<Node_30>> = Rc::new(RefCell::new(Ptr::<Node_30>::null()));
    let first: Value<Node_30> = Rc::new(RefCell::new(Node_30 {
        link: p.as_pointer(),
    }));
    let second: Value<Node_30> = Rc::new(RefCell::new(Node_30 {
        link: q.as_pointer(),
    }));
    (*p.borrow_mut()) = first.as_pointer();
    (*q.borrow_mut()) = first.as_pointer();
    let mut result: Ptr<Node_30> = {
        match ({ second.as_pointer() }, {
            (field!(*p.borrow(), link).cloned()).clone()
        }) {
            (__tmp_86, __tmp_87) => __tmp_87.with_mut(|__tmp_87| {
                (*__tmp_87) = __tmp_86;
                (*__tmp_87).clone()
            }),
        }
    };
    printf!(
        b"reference pointer %d %d\n",
        ({ (*p.borrow()).clone() } == { second.as_pointer() }) as i32,
        ({ (result).clone() } == { second.as_pointer() }) as i32
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Node_30 {
    #[offset(0)]
    #[byte_size(8)]
    pub link: Ptr<Ptr<Node_30>>,
}
pub fn test_reference_subfields_31() {
    let index: Value<Index_32> = Rc::new(RefCell::new(Index_32 { value: 0_u32 }));
    let other: Value<Index_32> = Rc::new(RefCell::new(Index_32 { value: 77_u32 }));
    let mut a: [Slot_33; 2] = [
        Slot_33 {
            ref_: index.as_pointer(),
        },
        Slot_33 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: u32 = {
        match ({ 1_u32 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_88, __tmp_89) => __tmp_89.with_mut(|__tmp_89| {
                (*__tmp_89) = (*__tmp_89).wrapping_add(__tmp_88);
                *__tmp_89
            }),
        }
    };
    printf!(
        b"reference subfield compound %d %d %d\n",
        result as i32,
        { (*index.borrow()).value } as i32,
        { (*other.borrow()).value } as i32
    );
    (*index.borrow_mut()).value = 0_u32;
    result = {
        match ({ 1_u32 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_90, __tmp_91) => __tmp_91.with_mut(|__tmp_91| {
                (*__tmp_91) = __tmp_90;
                *__tmp_91
            }),
        }
    };
    printf!(
        b"reference subfield simple %d %d %d\n",
        result as i32,
        { (*index.borrow()).value } as i32,
        { (*other.borrow()).value } as i32
    );
}
pub fn test_reference_subfields_34() {
    let index: Value<Index_35> = Rc::new(RefCell::new(Index_35 { value: 0_i16 }));
    let other: Value<Index_35> = Rc::new(RefCell::new(Index_35 { value: 77_i16 }));
    let mut a: [Slot_36; 2] = [
        Slot_36 {
            ref_: index.as_pointer(),
        },
        Slot_36 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: i16 = {
        match ({ 1 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_92, __tmp_93) => __tmp_93.with_mut(|__tmp_93| {
                (*__tmp_93) = (((*__tmp_93) as i32) + __tmp_92) as i16;
                *__tmp_93
            }),
        }
    };
    printf!(
        b"reference subfield compound %d %d %d\n",
        result as i32,
        { (*index.borrow()).value } as i32,
        { (*other.borrow()).value } as i32
    );
    (*index.borrow_mut()).value = 0_i16;
    result = {
        match ({ 1_i16 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_94, __tmp_95) => __tmp_95.with_mut(|__tmp_95| {
                (*__tmp_95) = __tmp_94;
                *__tmp_95
            }),
        }
    };
    printf!(
        b"reference subfield simple %d %d %d\n",
        result as i32,
        { (*index.borrow()).value } as i32,
        { (*other.borrow()).value } as i32
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Index_32 {
    #[offset(0)]
    pub value: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_33 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct Index_35 {
    #[offset(0)]
    pub value: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_36 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_35>,
}
pub fn test_captured_alias_37() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let p: Value<Ptr<i16>> = Rc::new(RefCell::new(x.as_pointer()));
    let f: Value<FnPtr<fn() -> i16>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Ptr<i16> = x.as_pointer();
            let p: Ptr<Ptr<i16>> = p.as_pointer();
        },
        || -> i16 {
            return {
                let __tmp_96 = {
                    (p.read()).write(-1_i32 as i16);
                    0.5_f64
                };
                x.write({ (((x.read()) as f64) + __tmp_96) as i16 });
                x.read()
            };
        }
    )));
    let mut result: i32 = ({ (*f.borrow()).call() }) as i32;
    printf!(
        b"captured outer alias %d %d\n",
        result,
        (*x.borrow()) as i32
    );
}
thread_local!(
    pub static global_38: Value<i32> = Rc::new(RefCell::new(10));
);
pub fn observe_global_39(mut assigned: i32) -> i32 {
    return assigned + global_38.with(|rc| *rc.borrow());
}
pub fn observe_40(mut assigned: i32, mut stored: Ptr<i32>) -> i32 {
    return { assigned } + { stored.read() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct GlobalRecord_Inner {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct GlobalRecord {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: GlobalRecord_Inner,
}
thread_local!(
    pub static global_record_41: Value<GlobalRecord> = Rc::new(RefCell::new(GlobalRecord {
        inner: GlobalRecord_Inner { value: 10 },
    }));
);
pub fn observe_record_42(mut assigned: i32) -> i32 {
    return assigned + { global_record_41.with(|rc| *rc.borrow()).inner.value };
}
thread_local!(
    pub static targets_43: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10, 20])));
);
thread_local!(
    pub static cursor_44: Value<Ptr<i32>> = Rc::new(RefCell::new(targets_43.with(|v| v.decay())));
);
pub fn test_borrows_45() {
    printf!(b"%d\n", {
        observe_global_39({
            global_38.with(|rc| *rc.borrow_mut() = 99);
            global_38.with(|rc| *rc.borrow())
        })
    });
    printf!(b"%d\n", {
        observe_global_39({
            global_38.with(|rc| *rc.borrow_mut() += 5);
            global_38.with(|rc| *rc.borrow())
        })
    });
    printf!(b"%d\n", {
        observe_global_39({
            let __rhs = { observe_40(0, global_38.with(|v| v.as_pointer())) };
            global_38.with(|rc| *rc.borrow_mut() = __rhs);
            global_38.with(|rc| *rc.borrow())
        })
    });
    let mut assigned: i32 = ({
        let __tmp_97 = {
            promoted_46.with(|rc| *rc.borrow_mut() = -1_i32 as i16);
            0.5_f64
        };
        promoted_46.with(|rc| {
            *rc.borrow_mut() = { ((promoted_46.with(|rc| *rc.borrow()) as f64) + __tmp_97) as i16 }
        });
        promoted_46.with(|rc| *rc.borrow())
    }) as i32;
    printf!(
        b"%d %d\n",
        assigned,
        promoted_46.with(|rc| *rc.borrow()) as i32
    );
    let aliased: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mut alias: Ptr<i16> = aliased.as_pointer();
    assigned = ({
        let __tmp_98 = {
            alias.write(-1_i32 as i16);
            0.5_f64
        };
        (*aliased.borrow_mut()) = { (((*aliased.borrow()) as f64) + __tmp_98) as i16 };
        *aliased.borrow()
    }) as i32;
    printf!(b"%d %d\n", assigned, (*aliased.borrow()) as i32);
    let mut enabled: bool = {
        let __tmp_99 = {
            {
                observe_40(0, global_38.with(|v| v.as_pointer()))
            };
            0.5_f64
        };
        flag_47.with(|rc| {
            *rc.borrow_mut() =
                { ((flag_47.with(|rc| *rc.borrow()) as u8 as f64) + __tmp_99) != 0.0 }
        });
        flag_47.with(|rc| *rc.borrow())
    };
    printf!(
        b"%d %d\n",
        enabled as i32,
        flag_47.with(|rc| *rc.borrow()) as i32
    );
    printf!(b"%d\n", {
        observe_record_42({
            {
                (*global_record_41.with(Value::clone).borrow_mut())
                    .inner
                    .value = 99;
                { global_record_41.with(|rc| *rc.borrow()).inner.value }
            }
        })
    });
    let mut shifted: Ptr<i32> = {
        let __tmp_100 = {
            cursor_44
                .with(|rc| *rc.borrow_mut() = targets_43.with(|v| v.decay()).offset((1) as isize));
            1_i32
        };
        cursor_44.with(|rc| {
            *rc.borrow_mut() =
                { (*cursor_44.with(Value::clone).borrow()).offset(-(__tmp_100 as isize)) }
        });
        (*cursor_44.with(Value::clone).borrow()).clone()
    };
    printf!(
        b"%d %d\n",
        ({ (*cursor_44.with(Value::clone).borrow()).clone() } == { targets_43.with(|v| v.decay()) })
            as i32,
        ({ (shifted).clone() } == { (*cursor_44.with(Value::clone).borrow()).clone() }) as i32
    );
    let local: Value<i32> = Rc::new(RefCell::new(10));
    printf!(b"%d\n", {
        observe_40(
            {
                {
                    (*local.borrow_mut()) = 99;
                    *local.borrow()
                }
            },
            local.as_pointer(),
        )
    });
    printf!(b"%d\n", {
        observe_40(
            {
                {
                    (*local.borrow_mut()) += 5;
                    *local.borrow()
                }
            },
            local.as_pointer(),
        )
    });
    let record: Value<Record_48> = Rc::new(RefCell::new(Record_48 { value: 10 }));
    printf!(b"%d\n", {
        observe_40(
            {
                {
                    (*record.borrow_mut()).value = 99;
                    { (*record.borrow()).value }
                }
            },
            field_ptr!(record.as_pointer(), value),
        )
    });
    printf!(b"%d\n", {
        observe_40(
            {
                {
                    (*record.borrow_mut()).value += 5;
                    { (*record.borrow()).value }
                }
            },
            field_ptr!(record.as_pointer(), value),
        )
    });
    let first: Value<Link_49> = <Value<Link_49>>::default();
    *first.borrow_mut() = Link_49 {
        next: (first.as_pointer()),
    };
    let second: Value<Link_49> = Rc::new(RefCell::new(Link_49 {
        next: (first.as_pointer()),
    }));
    let selector: Ptr<Ptr<Link_49>> = field_ptr!(first.as_pointer(), next);
    let mut selected: Ptr<Link_49> = {
        match ({ second.as_pointer() }, {
            field_ptr!(selector.read(), next)
        }) {
            (__tmp_101, __tmp_102) => __tmp_102.with_mut(|__tmp_102| {
                (*__tmp_102) = __tmp_101;
                (*__tmp_102).clone()
            }),
        }
    };
    printf!(
        b"%d %d\n",
        ({ (selected).clone() } == { second.as_pointer() }) as i32,
        ({ { (*first.borrow()).next.clone() } } == { second.as_pointer() }) as i32
    );
    object!(mut values, CxxVector<i32>, |values| CxxVector::construct(
        values,
        (1_usize, 10)
    ));
    printf!(b"%d\n", {
        observe_40(
            {
                match ({ 99 }, { (values).element(0_usize) }) {
                    (__tmp_103, __tmp_104) => __tmp_104.with_mut(|__tmp_104| {
                        (*__tmp_104) = __tmp_103;
                        *__tmp_104
                    }),
                }
            },
            (values).element(0_usize),
        )
    });
    printf!(b"%d\n", {
        observe_40(
            {
                match ({ 5 }, { (values).element(0_usize) }) {
                    (__tmp_105, __tmp_106) => __tmp_106.with_mut(|__tmp_106| {
                        (*__tmp_106) = (*__tmp_106) + __tmp_105;
                        *__tmp_106
                    }),
                }
            },
            (values).element(0_usize),
        )
    });
}
thread_local!(
    static promoted_46: Value<i16> = Rc::new(RefCell::new(10_i16));
);
thread_local!(
    static flag_47: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Record_48 {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Link_49 {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Link_49>,
}
thread_local!(
    pub static selected_values_50: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct IndexedBinding {}
impl IndexedBinding {
    pub fn get_1_0(this: LvalueRef<Self>) -> LvalueRef<u32> {
        let this = this.as_pointer();
        return LvalueRef::bind(selected_values_50.with(|v| v.decay()).offset({
            let __idx0 = (0) as usize;
            selected_values_50.with(|rc| rc.borrow()[__idx0])
        }));
    }
}
thread_local!(
    pub static value_51: Value<u32> = Rc::new(RefCell::new(1_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_IndexedBinding_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_element_0__IndexedBinding_ {}
pub fn test_binding_52() {
    let owner: Value<IndexedBinding> = Rc::new(RefCell::new(<IndexedBinding>::default()));
    let __decomp_53: Ptr<IndexedBinding> = owner.as_pointer();
    let value: Ptr<u32> =
        ({ IndexedBinding::get_1_0(LvalueRef::bind((__decomp_53).clone())) }).as_pointer();
    let mut result: u32 = {
        match ({ 1_u32 }, {
            ({ IndexedBinding::get_1_0(LvalueRef::bind((__decomp_53).clone())) }).as_pointer()
        }) {
            (__tmp_107, __tmp_108) => __tmp_108.with_mut(|__tmp_108| {
                (*__tmp_108) = (*__tmp_108).wrapping_add(__tmp_107);
                *__tmp_108
            }),
        }
    };
    printf!(b"binding compound %u %u\n", result, {
        let __idx0 = (0) as usize;
        selected_values_50.with(|rc| rc.borrow()[__idx0])
    });
}
thread_local!(
    pub static initializer_target_54: Value<u32> = Rc::new(RefCell::new(10_u32));
);
pub fn mutate_initializer_55() -> u32 {
    initializer_target_54.with(|rc| *rc.borrow_mut() = 20_u32);
    return 1_u32;
}
thread_local!(
    pub static initializer_result_56: Value<u32> = Rc::new(RefCell::new({
        let __tmp_109 = { mutate_initializer_55() };
        {
            let __rhs = {
                initializer_target_54
                    .with(|rc| *rc.borrow())
                    .wrapping_add(__tmp_109)
            };
            initializer_target_54.with(|rc| *rc.borrow_mut() = __rhs)
        };
        initializer_target_54.with(|rc| *rc.borrow())
    }));
);
pub fn test_alias_scopes_57(parameter: i16) {
    let parameter: Value<i16> = Rc::new(RefCell::new(parameter));
    let mut p: Ptr<i16> = parameter.as_pointer();
    let mut result: i16 = {
        let __tmp_110 = {
            p.write(-1_i32 as i16);
            0.5_f64
        };
        (*parameter.borrow_mut()) = { (((*parameter.borrow()) as f64) + __tmp_110) as i16 };
        *parameter.borrow()
    };
    printf!(
        b"parameter %d %d\n",
        result as i32,
        (*parameter.borrow()) as i32
    );
    let local: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mutate: Value<FnPtr<fn() -> f64>> = Rc::new(RefCell::new(lambda!(
        {
            let local: Ptr<i16> = local.as_pointer();
        },
        || -> f64 {
            local.write(-1_i32 as i16);
            return 0.5_f64;
        }
    )));
    result = {
        let __tmp_111 = { (*mutate.borrow()).call() };
        (*local.borrow_mut()) = { (((*local.borrow()) as f64) + __tmp_111) as i16 };
        *local.borrow()
    };
    printf!(b"capture %d %d\n", result as i32, (*local.borrow()) as i32);
    printf!(
        b"initializer %u %u\n",
        initializer_result_56.with(|rc| *rc.borrow()),
        initializer_target_54.with(|rc| *rc.borrow())
    );
}
pub fn test_boxed_array_58() {
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
    let mut p: Ptr<u32> = a.decay();
    let mut i: i32 = 0;
    let mut result: u32 = {
        match ({ 1_u32 }, {
            a.decay()
                .offset({ (*a.borrow())[(i.postfix_inc()) as usize] })
        }) {
            (__tmp_112, __tmp_113) => __tmp_113.with_mut(|__tmp_113| {
                (*__tmp_113) = (*__tmp_113).wrapping_add(__tmp_112);
                *__tmp_113
            }),
        }
    };
    printf!(
        b"boxed compound %d %d %d %d\n",
        i,
        result as i32,
        (*a.borrow())[(0) as usize] as i32,
        (p.read()) as i32
    );
    (*a.borrow_mut())[(0) as usize] = 0_u32;
    i = 0;
    result = {
        match ({ 1_u32 }, {
            a.decay()
                .offset({ (*a.borrow())[(i.postfix_inc()) as usize] })
        }) {
            (__tmp_114, __tmp_115) => __tmp_115.with_mut(|__tmp_115| {
                (*__tmp_115) = __tmp_114;
                *__tmp_115
            }),
        }
    };
    printf!(
        b"boxed simple %d %d %d %d\n",
        i,
        result as i32,
        (*a.borrow())[(0) as usize] as i32,
        (p.read()) as i32
    );
    result = {
        match ({ 1_u32 }, {
            saved_59.with(|v| v.decay()).offset({
                let __idx0 = (0) as usize;
                saved_59.with(|rc| rc.borrow()[__idx0])
            })
        }) {
            (__tmp_116, __tmp_117) => __tmp_117.with_mut(|__tmp_117| {
                (*__tmp_117) = (*__tmp_117).wrapping_add(__tmp_116);
                *__tmp_117
            }),
        }
    };
    printf!(
        b"static array %d %d\n",
        result as i32,
        ({
            let __idx0 = (0) as usize;
            saved_59.with(|rc| rc.borrow()[__idx0])
        }) as i32
    );
}
pub fn test_boxed_array_60() {
    let a: Value<Box<[i16]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i16, 20_i16, 30_i16])));
    let mut p: Ptr<i16> = a.decay();
    let mut i: i32 = 0;
    let mut result: i16 = {
        match ({ 1 }, {
            a.decay()
                .offset({ (*a.borrow())[(i.postfix_inc()) as usize] })
        }) {
            (__tmp_118, __tmp_119) => __tmp_119.with_mut(|__tmp_119| {
                (*__tmp_119) = (((*__tmp_119) as i32) + __tmp_118) as i16;
                *__tmp_119
            }),
        }
    };
    printf!(
        b"boxed compound %d %d %d %d\n",
        i,
        result as i32,
        (*a.borrow())[(0) as usize] as i32,
        (p.read()) as i32
    );
    (*a.borrow_mut())[(0) as usize] = 0_i16;
    i = 0;
    result = {
        match ({ 1_i16 }, {
            a.decay()
                .offset({ (*a.borrow())[(i.postfix_inc()) as usize] })
        }) {
            (__tmp_120, __tmp_121) => __tmp_121.with_mut(|__tmp_121| {
                (*__tmp_121) = __tmp_120;
                *__tmp_121
            }),
        }
    };
    printf!(
        b"boxed simple %d %d %d %d\n",
        i,
        result as i32,
        (*a.borrow())[(0) as usize] as i32,
        (p.read()) as i32
    );
    result = {
        match ({ 1 }, {
            saved_61.with(|v| v.decay()).offset({
                let __idx0 = (0) as usize;
                saved_61.with(|rc| rc.borrow()[__idx0])
            })
        }) {
            (__tmp_122, __tmp_123) => __tmp_123.with_mut(|__tmp_123| {
                (*__tmp_123) = (((*__tmp_123) as i32) + __tmp_122) as i16;
                *__tmp_123
            }),
        }
    };
    printf!(
        b"static array %d %d\n",
        result as i32,
        ({
            let __idx0 = (0) as usize;
            saved_61.with(|rc| rc.borrow()[__idx0])
        }) as i32
    );
}
thread_local!(
    static saved_59: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    static saved_61: Value<Box<[i16]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_i16, 20_i16, 30_i16])));
);
thread_local!(
    pub static global_array_62: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    pub static global_rows_63: Value<Box<[Box<[u32]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([0_u32, 10_u32]),
            Box::<[_]>::from([20_u32, 30_u32]),
        ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct IndexedMember {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: u32,
    #[offset(8)]
    pub promoted: i16,
}
thread_local!(
    pub static global_members_64: Value<Box<[IndexedMember]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            IndexedMember {
                key: 0,
                value: 10_u32,
                promoted: 10_i16,
            },
            IndexedMember {
                key: 1,
                value: 20_u32,
                promoted: 20_i16,
            },
        ])));
);
pub fn test_local_members_65() {
    let a: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ])));
    let mut p: Ptr<IndexedMember> = a.decay();
    let mut i: i32 = 0;
    let mut result: u32 = {
        match ({ 1_u32 }, {
            field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                value
            )
        }) {
            (__tmp_124, __tmp_125) => __tmp_125.with_mut(|__tmp_125| {
                (*__tmp_125) = (*__tmp_125).wrapping_add(__tmp_124);
                *__tmp_125
            }),
        }
    };
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    i = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                promoted
            )
        }) {
            (__tmp_126, __tmp_127) => __tmp_127.with_mut(|__tmp_127| {
                (*__tmp_127) = (((*__tmp_127) as i32) + __tmp_126) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        { (*a.borrow())[(0) as usize].promoted } as i32,
        { (*a.borrow())[(1) as usize].promoted } as i32
    );
    i = 0;
    result = {
        match ({ 99_u32 }, {
            field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                value
            )
        }) {
            (__tmp_128, __tmp_129) => __tmp_129.with_mut(|__tmp_129| {
                (*__tmp_129) = __tmp_128;
                *__tmp_129
            }),
        }
    };
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    printf!(b"member alias %u\n", field!(p, value).read());
}
pub fn test_global_members_66() {
    let mut i: i32 = 0;
    let mut result: u32 = {
        match ({ 1_u32 }, {
            field_ptr!(
                global_members_64.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_64.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_130, __tmp_131) => __tmp_131.with_mut(|__tmp_131| {
                (*__tmp_131) = (*__tmp_131).wrapping_add(__tmp_130);
                *__tmp_131
            }),
        }
    };
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_64.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_64.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    i = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                global_members_64.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_64.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            )
        }) {
            (__tmp_132, __tmp_133) => __tmp_133.with_mut(|__tmp_133| {
                (*__tmp_133) = (((*__tmp_133) as i32) + __tmp_132) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_64.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32,
        {
            ({
                let __idx0 = (1) as usize;
                global_members_64.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32
    );
    i = 0;
    result = {
        match ({ 99_u32 }, {
            field_ptr!(
                global_members_64.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_64.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_134, __tmp_135) => __tmp_135.with_mut(|__tmp_135| {
                (*__tmp_135) = __tmp_134;
                *__tmp_135
            }),
        }
    };
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_64.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_64.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
pub fn test_static_members_67() {
    let mut i: i32 = 0;
    let mut result: u32 = {
        match ({ 1_u32 }, {
            field_ptr!(
                a_68.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_68.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_136, __tmp_137) => __tmp_137.with_mut(|__tmp_137| {
                (*__tmp_137) = (*__tmp_137).wrapping_add(__tmp_136);
                *__tmp_137
            }),
        }
    };
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_68.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_68.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    i = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                a_68.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_68.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            )
        }) {
            (__tmp_138, __tmp_139) => __tmp_139.with_mut(|__tmp_139| {
                (*__tmp_139) = (((*__tmp_139) as i32) + __tmp_138) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        {
            ({
                let __idx0 = (0) as usize;
                a_68.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32,
        {
            ({
                let __idx0 = (1) as usize;
                a_68.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32
    );
    i = 0;
    result = {
        match ({ 99_u32 }, {
            field_ptr!(
                a_68.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_68.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_140, __tmp_141) => __tmp_141.with_mut(|__tmp_141| {
                (*__tmp_141) = __tmp_140;
                *__tmp_141
            }),
        }
    };
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_68.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_68.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
thread_local!(
    static a_68: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ])));
);
thread_local!(
    pub static scoped_values_69: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])));
);
thread_local!(
    pub static scoped_pointers_70: Value<Box<[Ptr<u32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            scoped_values_69.with(|v| v.decay())
        ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct PointerSelector {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<u32>,
}
thread_local!(
    pub static scoped_record_71: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_69.with(|v| v.decay()),
    }));
);
pub fn test_scoped_pointer_selectors_72() {
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut a: u32 = {
        elem!(
            {
                let __idx0 = (i) as usize;
                scoped_pointers_70.with(|rc| rc.borrow()[__idx0].clone())
            },
            j
        )
        .write(3_u32);
        elem!(
            {
                let __idx0 = (i) as usize;
                scoped_pointers_70.with(|rc| rc.borrow()[__idx0].clone())
            },
            j
        )
        .read()
    };
    let mut b: u32 = {
        elem!(
            {
                let __idx0 = (i) as usize;
                saved_73.with(|rc| rc.borrow()[__idx0].clone())
            },
            j
        )
        .write(4_u32);
        elem!(
            {
                let __idx0 = (i) as usize;
                saved_73.with(|rc| rc.borrow()[__idx0].clone())
            },
            j
        )
        .read()
    };
    let mut c: u32 = {
        elem!(
            { (*scoped_record_71.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .write(5_u32);
        elem!(
            { (*scoped_record_71.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .read()
    };
    let mut d: u32 = {
        elem!(
            { (*saved_record_74.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .write(6_u32);
        elem!(
            { (*saved_record_74.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .read()
    };
    printf!(b"scoped pointers %u %u %u %u %u\n", a, b, c, d, {
        let __idx0 = (j) as usize;
        scoped_values_69.with(|rc| rc.borrow()[__idx0])
    });
}
thread_local!(
    static saved_73: Value<Box<[Ptr<u32>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        scoped_values_69.with(|v| v.decay()),
    ])));
);
thread_local!(
    static saved_record_74: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_69.with(|v| v.decay()),
    }));
);
pub fn test_stable_containers_75() {
    let k: Value<i32> = Rc::new(RefCell::new(1));
    let mut key: u8 = 3_u8;
    object!(mut buf, CxxVector<u8>, |buf| CxxVector::construct(
        buf,
        (2_usize, 10_u8)
    ));
    {
        match ({ key as i32 }, {
            (buf).element({ (*k.borrow()) as usize })
        }) {
            (__tmp_142, __tmp_143) => __tmp_143.with_mut(|__tmp_143| {
                (*__tmp_143) = (((*__tmp_143) as i32) ^ __tmp_142) as u8;
            }),
        }
    };
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[u32]>::from([10_u32, 20_u32])));
    (*a.borrow_mut())[(*k.borrow()) as usize] =
        { ({ (*a.borrow())[(*k.borrow()) as usize] }).wrapping_add(1_u32 as u32) };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    (*s.borrow_mut())[(*k.borrow()) as usize] =
        { (({ (*s.borrow())[(*k.borrow()) as usize] } as i32) + 1) as i8 };
    object!(owner, Counts_76, |owner| {
        CxxVector::construct(
            field_ptr!(owner.clone(), counts),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])))).decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    {
        match ({ 1_u32 }, {
            { ((*owner.borrow()).counts).element({ (*k.borrow()) as usize }) }
        }) {
            (__tmp_144, __tmp_145) => __tmp_145.with_mut(|__tmp_145| {
                (*__tmp_145) = (*__tmp_145).wrapping_add(__tmp_144);
            }),
        }
    };
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (2_usize, 10)
    ));
    object!(vector_values, CxxVector<u32>, |vector_values| {
        CxxVector::construct(vector_values.clone(), (2_usize, 10_u32))
    });
    let vr: Ptr<CxxVector<u32>> = vector_values.as_pointer();
    {
        match ({ 1_u32 }, {
            { (*vr.upgrade().deref()).element({ (*k.borrow()) as usize }) }
        }) {
            (__tmp_146, __tmp_147) => __tmp_147.with_mut(|__tmp_147| {
                (*__tmp_147) = (*__tmp_147).wrapping_add(__tmp_146);
            }),
        }
    };
    object!(mut ps, CxxVector<Pair_77>, |ps| CxxVector::construct(
        ps,
        (2_usize, Pair_77 { u: 10_u32, f: 20 })
    ));
    {
        match ({ 1_u32 }, {
            field_ptr!((ps).element({ (*k.borrow()) as usize }), u)
        }) {
            (__tmp_148, __tmp_149) => __tmp_149.with_mut(|__tmp_149| {
                (*__tmp_149) = (*__tmp_149).wrapping_add(__tmp_148);
            }),
        }
    };
    let mut compound: i32 = {
        match ({ 1 }, { (v).element({ (*k.borrow()) as usize }) }) {
            (__tmp_150, __tmp_151) => __tmp_151.with_mut(|__tmp_151| {
                (*__tmp_151) = (*__tmp_151) + __tmp_150;
                *__tmp_151
            }),
        }
    };
    let mut simple: i32 = {
        match ({ 2 }, { (v).element({ (*k.borrow()) as usize }) }) {
            (__tmp_152, __tmp_153) => __tmp_153.with_mut(|__tmp_153| {
                (*__tmp_153) = __tmp_152;
                *__tmp_153
            }),
        }
    };
    let mut member: i32 = {
        match ({ 4 }, {
            field_ptr!((ps).element({ (*k.borrow()) as usize }), f)
        }) {
            (__tmp_154, __tmp_155) => __tmp_155.with_mut(|__tmp_155| {
                (*__tmp_155) = __tmp_154;
                *__tmp_155
            }),
        }
    };
    object!(mut g, CxxVector<CxxVector<i32>>, |g| {
        temporary!(__tmp_156: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::construct(
            g,
            (
                2_usize,
                (temporary!(
                    __tmp_156,
                    CxxVector::construct(__tmp_156.as_pointer(), (2_usize, 10))
                ))
                .bind_lvalue_const(),
            ),
        )
    });
    let mut nested: i32 = {
        match ({ 5 }, {
            {
                (*(g).element({ (*k.borrow()) as usize }).upgrade().deref())
                    .element({ (*k.borrow()) as usize })
            }
        }) {
            (__tmp_157, __tmp_158) => __tmp_158.with_mut(|__tmp_158| {
                (*__tmp_158) = __tmp_157;
                *__tmp_158
            }),
        }
    };
    let row: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])));
    let pointers: Value<Box<[Ptr<u32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([row.decay(), row.decay()])));
    let mut rows: Ptr<Ptr<u32>> = pointers.decay();
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut indirect: u32 = {
        elem!(elem!(rows, i).read(), j).write(3_u32);
        elem!(elem!(rows, i).read(), j).read()
    };
    printf!(
        b"containers %u %u %d %u %u %u %d %d %d %d %u\n",
        ((buf).element({ (*k.borrow()) as usize }).read()) as u32,
        { (*a.borrow())[(*k.borrow()) as usize] },
        { (*s.borrow())[(*k.borrow()) as usize] } as i32,
        ({ ((*owner.borrow()).counts).element({ (*k.borrow()) as usize }) }).read(),
        ({ (*vr.upgrade().deref()).element({ (*k.borrow()) as usize }) }).read(),
        field!((ps).element({ (*k.borrow()) as usize }), u).read(),
        compound,
        simple,
        member,
        nested,
        indirect
    );
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
    let mut iterator_value: u32 = ({
        match ({ 1_u32 }, {
            (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer()
        }) {
            (__tmp_159, __tmp_160) => __tmp_160.with_mut(|__tmp_160| {
                (*__tmp_160) = (((*__tmp_160) as u32).wrapping_add(__tmp_159)) as i32;
                *__tmp_160
            }),
        }
    }) as u32;
    object!(m, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_1());
    (  { std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) }   ).as_pointer() .write( 10_u32 ) ;
    let mut mapped_value: u32 = {
        match ({ 1_u32 }, {
            (  { std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) }   ).as_pointer()
        }) {
            (__tmp_161, __tmp_162) => __tmp_162.with_mut(|__tmp_162| {
                (*__tmp_162) = (*__tmp_162).wrapping_add(__tmp_161);
                *__tmp_162
            }),
        }
    };
    printf!(b"nonflat values %u %u\n", iterator_value, mapped_value);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Counts_76 {
    #[offset(0)]
    #[byte_size(24)]
    pub counts: CxxVector<u32>,
}
impl Counts_76 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Counts_76>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, counts),
            ((field_ptr!(_a0, counts)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, counts), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair_77 {
    #[offset(0)]
    pub u: u32,
    #[offset(4)]
    pub f: i32,
}
pub fn test_library_call_78() {
    let n: Value<i32> = Rc::new(RefCell::new(0));
    let mut p: Ptr<i32> = n.as_pointer();
    (*n.borrow_mut()) = (({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"library call")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    } >= 0) as i32)
        + 1;
    printf!(b"library call %d\n", p.read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_stable_containers_75()
    };
    {
        test_scoped_pointer_selectors_72()
    };
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10, 20])));
    let mut index: i32 = 1;
    let mut value: i32 = {
        (*a.borrow_mut())[(index) as usize] = 99;
        (*a.borrow())[(index) as usize]
    };
    printf!(
        b"stable index %d %d %d %d\n",
        index,
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    value = {
        (*a.borrow_mut())[(index - 1) as usize] = 42;
        (*a.borrow())[(index - 1) as usize]
    };
    printf!(
        b"stable arithmetic %d %d %d\n",
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut selector: Index_79 = Index_79 { value: 1 };
    value = {
        (*a.borrow_mut())[(selector.value) as usize] = 88;
        (*a.borrow())[(selector.value) as usize]
    };
    let rows: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2]),
        Box::<[_]>::from([3, 4]),
    ])));
    let mut row_value: i32 = {
        (*rows.borrow_mut())[(index) as usize][(index) as usize] = 55;
        (*rows.borrow())[(index) as usize][(index) as usize]
    };
    printf!(
        b"stable composite %d %d %d\n",
        value,
        (*a.borrow())[(1) as usize],
        row_value
    );
    let alias: Ptr<i32> = a.decay().offset(0);
    alias.write(0);
    value = {
        match ({ 1 }, { a.decay().offset(alias.read()) }) {
            (__tmp_163, __tmp_164) => __tmp_164.with_mut(|__tmp_164| {
                (*__tmp_164) = __tmp_163;
                *__tmp_164
            }),
        }
    };
    printf!(
        b"aliased index %d %d %d\n",
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut pointer: Ptr<i32> = a.decay();
    let reference: Ptr<i32> = a.decay();
    value = {
        elem!(pointer, index).write(66);
        elem!(pointer, index).read()
    };
    let mut reference_value: i32 = {
        elem!(reference, index).write(77);
        elem!(reference, index).read()
    };
    let mut deref_value: i32 = {
        pointer.write(55);
        pointer.read()
    };
    printf!(
        b"stable indirect %d %d %d %d %d\n",
        value,
        reference_value,
        deref_value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut indices: [i32; 2] = [1, 0];
    value = {
        elem!(pointer, selector.value).write(55);
        elem!(pointer, selector.value).read()
    };
    reference_value = {
        elem!(reference, indices[(0) as usize]).write(44);
        elem!(reference, indices[(0) as usize]).read()
    };
    deref_value = {
        (pointer.offset((selector.value) as isize)).write(33);
        (pointer.offset((selector.value) as isize)).read()
    };
    printf!(
        b"aggregate selectors %d %d %d %d\n",
        value,
        reference_value,
        deref_value,
        (*a.borrow())[(1) as usize]
    );
    let mut owner: Owner_80 = Owner_80 {
        values: Box::<[_]>::from([0, 20]),
        index: 0,
    };
    value = {
        match (
            { 1 },
            &mut (owner.values[(owner.values[(0) as usize]) as usize]),
        ) {
            (__tmp_165, __tmp_166) => {
                (*__tmp_166) = __tmp_165;
                *__tmp_166
            }
        }
    };
    reference_value = {
        owner.values[(owner.index) as usize] = 11;
        owner.values[(owner.index) as usize]
    };
    printf!(
        b"owner selectors %d %d %d %d\n",
        value,
        reference_value,
        owner.values[(0) as usize],
        owner.values[(1) as usize]
    );
    let alias_selector: Value<Index_79> = Rc::new(RefCell::new(Index_79 { value: 0 }));
    let mut member_alias: Ptr<i32> = field_ptr!(alias_selector.as_pointer(), value);
    value = {
        match ({ 1 }, {
            member_alias.offset(({ (*alias_selector.borrow()).value }) as isize)
        }) {
            (__tmp_167, __tmp_168) => __tmp_168.with_mut(|__tmp_168| {
                (*__tmp_168) = __tmp_167;
                *__tmp_168
            }),
        }
    };
    printf!(b"member alias %d %d\n", value, {
        (*alias_selector.borrow()).value
    });
    let self_index: Value<i32> = Rc::new(RefCell::new(0));
    let mut self_: Ptr<i32> = self_index.as_pointer();
    value = {
        match ({ 1 }, { self_.offset((*self_index.borrow()) as isize) }) {
            (__tmp_169, __tmp_170) => __tmp_170.with_mut(|__tmp_170| {
                (*__tmp_170) = __tmp_169;
                *__tmp_170
            }),
        }
    };
    printf!(b"aliased indirect %d %d\n", value, *self_index.borrow());
    let captured_index: Value<i32> = Rc::new(RefCell::new(0));
    let captured_pointer: Value<Ptr<i32>> = Rc::new(RefCell::new(captured_index.as_pointer()));
    let assign_captured: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let captured_pointer: Ptr<Ptr<i32>> = captured_pointer.as_pointer();
            let captured_index: Ptr<i32> = captured_index.as_pointer();
        },
        || -> i32 {
            return {
                match ({ 10000 }, {
                    (captured_pointer.read()).offset((captured_index.read()) as isize)
                }) {
                    (__tmp_171, __tmp_172) => __tmp_172.with_mut(|__tmp_172| {
                        (*__tmp_172) = __tmp_171;
                        *__tmp_172
                    }),
                }
            };
        }
    )));
    value = { (*assign_captured.borrow()).call() };
    printf!(
        b"captured indirect %d %d\n",
        value,
        *captured_index.borrow()
    );
    {
        test_local_members_65()
    };
    {
        test_global_members_66()
    };
    {
        test_static_members_67()
    };
    {
        test_reference_members_21()
    };
    {
        test_reference_members_23()
    };
    {
        test_reference_members_25()
    };
    {
        test_pointer_elements_27()
    };
    {
        test_reference_pointer_29()
    };
    {
        test_reference_subfields_31()
    };
    {
        test_reference_subfields_34()
    };
    {
        test_captured_alias_37()
    };
    {
        test_16()
    };
    {
        test_17()
    };
    {
        test_18()
    };
    {
        test_comma_19()
    };
    {
        test_comma_20()
    };
    let values: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])));
    let ref_: Ptr<u32> = values.decay();
    let mut i: i32 = 0;
    let mut result: u32 = {
        match ({ 5_u32 }, {
            {
                i.prefix_inc();
                (ref_).clone()
            }
            .offset((0) as isize)
        }) {
            (__tmp_173, __tmp_174) => __tmp_174.with_mut(|__tmp_174| {
                (*__tmp_174) = (*__tmp_174).wrapping_add(__tmp_173);
                *__tmp_174
            }),
        }
    };
    printf!(
        b"array reference %d %u %u\n",
        i,
        result,
        (*values.borrow())[(0) as usize]
    );
    {
        test_borrows_45()
    };
    {
        test_binding_52()
    };
    {
        test_library_call_78()
    };
    {
        test_alias_scopes_57(10_i16)
    };
    {
        test_boxed_array_58()
    };
    {
        test_boxed_array_60()
    };
    let mut global_result: u32 = {
        match ({ 1_u32 }, {
            global_array_62.with(|v| v.decay()).offset({
                let __idx0 = (0) as usize;
                global_array_62.with(|rc| rc.borrow()[__idx0])
            })
        }) {
            (__tmp_175, __tmp_176) => __tmp_176.with_mut(|__tmp_176| {
                (*__tmp_176) = (*__tmp_176).wrapping_add(__tmp_175);
                *__tmp_176
            }),
        }
    };
    printf!(b"global array %u %u\n", global_result, {
        let __idx0 = (0) as usize;
        global_array_62.with(|rc| rc.borrow()[__idx0])
    });
    i = 0;
    result = {
        match ({ 1_u32 }, {
            global_rows_63
                .with(|v| v.decay())
                .offset({
                    let __idx0 = (i.postfix_inc()) as usize;
                    let __idx1 = (0) as usize;
                    global_rows_63.with(|rc| rc.borrow()[__idx0][__idx1])
                })
                .decay()
                .offset(0)
        }) {
            (__tmp_177, __tmp_178) => __tmp_178.with_mut(|__tmp_178| {
                (*__tmp_178) = (*__tmp_178).wrapping_add(__tmp_177);
                *__tmp_178
            }),
        }
    };
    printf!(
        b"nested array %d %u %u %u\n",
        i,
        result,
        {
            let __idx0 = (0) as usize;
            let __idx1 = (0) as usize;
            global_rows_63.with(|rc| rc.borrow()[__idx0][__idx1])
        },
        {
            let __idx0 = (1) as usize;
            let __idx1 = (0) as usize;
            global_rows_63.with(|rc| rc.borrow()[__idx0][__idx1])
        }
    );
    return 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Index_79 {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Owner_80 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub values: Box<[i32]>,
    #[offset(8)]
    pub index: i32,
}
pub fn allocator_allocate_81(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_82(
    self_: LvalueRef<CxxAllocator<u8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u8> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_83(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_84(
    self_: LvalueRef<CxxAllocator<Pair_77>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Pair_77> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Pair_77> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_85(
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
pub fn allocator_max_size_86(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_87(_a0: LvalueRef<Const<CxxAllocator<u8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u8>() as u64) as usize;
}
pub fn allocator_max_size_88(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub fn allocator_max_size_89(_a0: LvalueRef<Const<CxxAllocator<Pair_77>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_90(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_construct_91(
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
pub fn allocator_construct_92(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: Ptr<u8>,
    args: LvalueRef<Const<u8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_93(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: LvalueRef<Const<u32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_94(
    _a0: LvalueRef<CxxAllocator<Pair_77>>,
    mut object: Ptr<Pair_77>,
    args: LvalueRef<Const<Pair_77>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Pair_77>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_95(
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
pub fn allocator_construct_96(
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
pub fn allocator_construct_97(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: Ptr<u8>,
    args: RvalueRef<u8>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_98(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_99(
    _a0: LvalueRef<CxxAllocator<Pair_77>>,
    mut object: Ptr<Pair_77>,
    args: RvalueRef<Pair_77>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Pair_77>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_100(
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
pub fn allocator_destroy_101(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_102(_a0: LvalueRef<CxxAllocator<u8>>, mut object: Ptr<u8>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_103(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_104(_a0: LvalueRef<CxxAllocator<Pair_77>>, mut object: Ptr<Pair_77>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_105(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_operator_EqualEqual_106(
    _a0: LvalueRef<Const<CxxAllocator<u32>>>,
    _a1: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<u32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<u32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pair_77 {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair_77 {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = global_38.with(|_| ());
    let _ = global_record_41.with(|_| ());
    let _ = targets_43.with(|_| ());
    let _ = cursor_44.with(|_| ());
    let _ = selected_values_50.with(|_| ());
    let _ = value_51.with(|_| ());
    let _ = initializer_target_54.with(|_| ());
    let _ = initializer_result_56.with(|_| ());
    let _ = global_array_62.with(|_| ());
    let _ = global_rows_63.with(|_| ());
    let _ = global_members_64.with(|_| ());
    let _ = scoped_values_69.with(|_| ());
    let _ = scoped_pointers_70.with(|_| ());
    let _ = scoped_record_71.with(|_| ());
}
