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
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i32>>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        let value = value.const_cast();
        CxxVector::push_back(
            (field!(this, container_).cloned()).bind_lvalue(),
            value.read(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind((container).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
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
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_5(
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
pub fn __cpp2rust_same_allocator_6(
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
pub fn __cpp2rust_takes_memory_7(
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
pub fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_9(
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
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
pub fn __cpp2rust_tree_next_10(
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
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_10(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_10(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_previous_11(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_5 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_16 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_11 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_15 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_5(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( *( *temporary!(__tmp_4,   { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_11(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        {
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        };
        return;
    }
    fn __try_emplace_18_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = {
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        };
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl P {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, a).read() } < { field!(o, a).read() };
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, a).read() } == { field!(o, a).read() };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, n).write(field!(_a0, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(0_i32);
        field!(this, n).write(vec![0]);
    }
}
pub fn pr_18(mut t: Ptr<i8>, c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = c.const_cast();
    printf!(b"%s:", (t).clone());
    {
        let __begin0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).begin()));
        let __end0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            printf!(b" %d", (x.read()) as i32);
        }
    }
    printf!(b"\n");
}
pub fn odd_19(mut x: i32) -> bool {
    return (x % 2) != 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
            ]))))
            .decay(),
            10
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_6 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_7, {
                    let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                    Addition::addition(
                        __tmp_7.as_pointer(),
                        (temporary!(__tmp_8 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_9 = Rc::new(RefCell::new((*v.borrow()).end())));
                rotate_20(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_6.as_pointer()),
                    ParameterObject::bind(__tmp_7.as_pointer()),
                    ParameterObject::bind(__tmp_9.as_pointer()),
                )
            };
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"rot"),
            LvalueRef::bind(v.as_pointer()),
        )
    };
    object!(m, RandomAccessIterator<i32>, |m| {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_10 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_11 = Rc::new(RefCell::new((*v.borrow()).end())));
            partition_21(
                m.clone(),
                ParameterObject::bind(__tmp_10.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
                FnPtr::<fn(i32) -> bool>::new(odd_19),
            )
        }
    });
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (match (temporary!(
                __tmp_13 = Rc::new(RefCell::new((*v.borrow()).begin()))
            ),)
            {
                (__tmp_12,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (m.as_pointer()).bind_lvalue_const(),
                            ((__tmp_12).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_14 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_15 = Rc::new(RefCell::new((*v.borrow()).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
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
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_16 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_17 = Rc::new(RefCell::new((*v.borrow()).end())));
                stable_partition_22(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_16.as_pointer()),
                    ParameterObject::bind(__tmp_17.as_pointer()),
                    FnPtr::<fn(i32) -> bool>::new(odd_19),
                )
            };
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"sp"),
            LvalueRef::bind(v.as_pointer()),
        )
    };
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_18 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_19 = Rc::new(RefCell::new((*v.borrow()).end())));
            make_heap_23(
                ParameterObject::bind(__tmp_18.as_pointer()),
                ParameterObject::bind(__tmp_19.as_pointer()),
            )
        }
    };
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), 42);
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_20 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_21 = Rc::new(RefCell::new((*v.borrow()).end())));
            push_heap_24(
                ParameterObject::bind(__tmp_20.as_pointer()),
                ParameterObject::bind(__tmp_21.as_pointer()),
            )
        }
    };
    printf!(b"%d\n", ({ (*v.borrow()).front() }).read());
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_22 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_23 = Rc::new(RefCell::new((*v.borrow()).end())));
            pop_heap_25(
                ParameterObject::bind(__tmp_22.as_pointer()),
                ParameterObject::bind(__tmp_23.as_pointer()),
            )
        }
    };
    printf!(b"%d\n", ({ (*v.borrow()).back() }).read());
    CxxVector::pop_back((v.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_24 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_25 = Rc::new(RefCell::new((*v.borrow()).end())));
            sort_heap_26(
                ParameterObject::bind(__tmp_24.as_pointer()),
                ParameterObject::bind(__tmp_25.as_pointer()),
            )
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"heap"),
            LvalueRef::bind(v.as_pointer()),
        )
    };
    object!(a, CxxVector<i32>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 3, 5, 7,])))).decay(),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut b, CxxVector<i32>, |b| CxxVector::construct(
        b,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([3, 4, 5, 6,])))).decay(),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(o, CxxVector<i32>, |o| CxxVector::construct(o.clone(), ()));
    {
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_26 = Rc::new(RefCell::new((*a.borrow()).begin())));
            temporary!(__tmp_27 = Rc::new(RefCell::new((*a.borrow()).end())));
            temporary!(__tmp_28 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_29 = Rc::new(RefCell::new((b).end())));
            set_union_27(
                ParameterObject::bind(__tmp_26.as_pointer()),
                ParameterObject::bind(__tmp_27.as_pointer()),
                ParameterObject::bind(__tmp_28.as_pointer()),
                ParameterObject::bind(__tmp_29.as_pointer()),
                { back_inserter_0(LvalueRef::bind(o.as_pointer())) },
            )
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"un"),
            LvalueRef::bind(o.as_pointer()),
        )
    };
    CxxVector::clear((o.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_30 = Rc::new(RefCell::new((*a.borrow()).begin())));
            temporary!(__tmp_31 = Rc::new(RefCell::new((*a.borrow()).end())));
            temporary!(__tmp_32 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_33 = Rc::new(RefCell::new((b).end())));
            set_intersection_28(
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
                ParameterObject::bind(__tmp_32.as_pointer()),
                ParameterObject::bind(__tmp_33.as_pointer()),
                { back_inserter_0(LvalueRef::bind(o.as_pointer())) },
            )
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"in"),
            LvalueRef::bind(o.as_pointer()),
        )
    };
    CxxVector::clear((o.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_34 = Rc::new(RefCell::new((*a.borrow()).begin())));
            temporary!(__tmp_35 = Rc::new(RefCell::new((*a.borrow()).end())));
            temporary!(__tmp_36 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_37 = Rc::new(RefCell::new((b).end())));
            merge_29(
                ParameterObject::bind(__tmp_34.as_pointer()),
                ParameterObject::bind(__tmp_35.as_pointer()),
                ParameterObject::bind(__tmp_36.as_pointer()),
                ParameterObject::bind(__tmp_37.as_pointer()),
                { back_inserter_0(LvalueRef::bind(o.as_pointer())) },
            )
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"mg"),
            LvalueRef::bind(o.as_pointer()),
        )
    };
    CxxVector::clear((o.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_38 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_39 = Rc::new(RefCell::new((*v.borrow()).end())));
            copy_if_30(
                ParameterObject::bind(__tmp_38.as_pointer()),
                ParameterObject::bind(__tmp_39.as_pointer()),
                { back_inserter_0(LvalueRef::bind(o.as_pointer())) },
                FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                    {
                        return x > 5;
                    }
                }),
            )
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"ci"),
            LvalueRef::bind(o.as_pointer()),
        )
    };
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2])));
    let mut __do_while = true;
    'loop_: while __do_while
        || ({ next_permutation_31(arr.decay(), arr.decay().offset((3) as isize)) })
    {
        __do_while = false;
        printf!(
            b"%d%d%d ",
            (*arr.borrow())[(0) as usize],
            (*arr.borrow())[(1) as usize],
            (*arr.borrow())[(2) as usize]
        );
    }
    printf!(b"\n");
    object!(ps, CxxVector<P>, |ps| {
        temporary!(__tmp_40: Value<Box<[ P ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            ps.clone(),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_40 = Rc::new(RefCell::new(Box::<[_]>::from([
                        P {
                            a: 3,
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        },
                        P {
                            a: 1,
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        },
                        P {
                            a: 2,
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        },
                    ])))
                )
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_41: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_41 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_42 = Rc::new(RefCell::new((*ps.borrow()).end())));
            sort_32(
                ParameterObject::bind(__tmp_41.as_pointer()),
                ParameterObject::bind(__tmp_42.as_pointer()),
                {
                    FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(
                        |x: LvalueRef<Const<P>>, y: LvalueRef<Const<P>>| -> bool {
                            {
                                let x = x.const_cast();
                                let y = y.const_cast();
                                return ((*x.upgrade().deref()).n)
                                    .compare_chars(((*y.upgrade().deref()).n).chars())
                                    .is_gt();
                            }
                        },
                    )
                },
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new((*ps.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((*ps.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%s", field_ref!(p, n).decay());
        }
    }
    object!(it, RandomAccessIterator<P>, |it| {
        temporary!(__tmp_43: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_43 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_44 = Rc::new(RefCell::new((*ps.borrow()).end())));
            find_if_33(
                it.clone(),
                ParameterObject::bind(__tmp_43.as_pointer()),
                ParameterObject::bind(__tmp_44.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(|p: LvalueRef<Const<P>>| -> bool {
                    {
                        let p = p.const_cast();
                        return field!(p, a).read() == 2;
                    }
                }),
            )
        }
    });
    printf!(
        b" %s\n",
        field_ref!(
            Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer(),
            n
        )
        .decay()
    );
    {
        temporary!(__tmp_45: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_45 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_46, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                Addition::addition(
                    __tmp_46.as_pointer(),
                    (temporary!(__tmp_47 = Rc::new(RefCell::new((*ps.borrow()).begin()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_48 = Rc::new(RefCell::new((*ps.borrow()).end())));
            partial_sort_34(
                ParameterObject::bind(__tmp_45.as_pointer()),
                ParameterObject::bind(__tmp_46.as_pointer()),
                ParameterObject::bind(__tmp_48.as_pointer()),
            )
        }
    };
    printf!(
        b"%s\n",
        field_ref!({ (*ps.borrow()).element(0_usize) }, n).decay()
    );
    {
        temporary!(__tmp_51: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            (ps.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_49,
                Constructor::construct(
                    __tmp_49.as_pointer(),
                    ((temporary!(__tmp_50, {
                        temporary!(__tmp_51 = Rc::new(RefCell::new((*ps.borrow()).begin())));
                        temporary!(__tmp_52 = Rc::new(RefCell::new((*ps.borrow()).end())));
                        remove_if_35(
                            __tmp_50.as_pointer(),
                            ParameterObject::bind(__tmp_51.as_pointer()),
                            ParameterObject::bind(__tmp_52.as_pointer()),
                            FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(
                                |p: LvalueRef<Const<P>>| -> bool {
                                    {
                                        let p = p.const_cast();
                                        return field!(p, a).read() == 1;
                                    }
                                },
                            ),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_53,
                Constructor::construct(
                    __tmp_53.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*ps.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    printf!(b"%zu\n", (*ps.borrow()).size());
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_54: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_54 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
            temporary!(
                __tmp_55 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            reverse_36(
                ParameterObject::bind(__tmp_54.as_pointer()),
                ParameterObject::bind(__tmp_55.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_56: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_56 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
            temporary!(
                __tmp_57 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            temporary!(__tmp_58 = Rc::new(RefCell::new('l' as i8)));
            temporary!(__tmp_59 = Rc::new(RefCell::new('L' as i8)));
            replace_37(
                ParameterObject::bind(__tmp_56.as_pointer()),
                ParameterObject::bind(__tmp_57.as_pointer()),
                LvalueRef::bind(__tmp_58.as_pointer()),
                LvalueRef::bind(__tmp_59.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_60: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s %d\n",
            s.decay(),
            ({
                temporary!(__tmp_60 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
                temporary!(
                    __tmp_61 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (s.decay()).to_last()
                    )))
                );
                temporary!(__tmp_62 = Rc::new(RefCell::new('L' as i8)));
                count_38(
                    ParameterObject::bind(__tmp_60.as_pointer()),
                    ParameterObject::bind(__tmp_61.as_pointer()),
                    LvalueRef::bind(__tmp_62.as_pointer()),
                )
            }) as i32
        )
    };
    object!(j, Vec<i8>, |j| {
        temporary!(__tmp_63: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_63 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_64 = Rc::new(RefCell::new((*ps.borrow()).end())));
            temporary!(
                __tmp_65 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            accumulate_39(
                j.clone(),
                ParameterObject::bind(__tmp_63.as_pointer()),
                ParameterObject::bind(__tmp_64.as_pointer()),
                ParameterObject::bind(__tmp_65.as_pointer()),
                {
                    FnPtr::<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<P>>)>::new(
                        |__return: Ptr<Vec<i8>>,
                         acc: ParameterObject<Vec<i8>>,
                         p: LvalueRef<Const<P>>| {
                            {
                                let acc = acc.as_pointer();
                                let p = p.const_cast();
                                __return.write({
                                    let mut __s = { (*acc.upgrade().deref()).clone() };
                                    __s.append_chars(((*p.upgrade().deref()).n).chars());
                                    __s
                                });
                                return;
                            }
                        },
                    )
                },
            )
        }
    });
    printf!(b"%s\n", j.decay());
    {
        temporary!(__tmp_67: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_66: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_68: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                temporary!(
                    __tmp_66 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_67 = Rc::new(RefCell::new(Box::<[_]>::from([4, 2, 8,]))))
                            .decay(),
                        3
                    )))
                );
                min_40(ParameterObject::bind(__tmp_66.as_pointer()))
            },
            {
                temporary!(
                    __tmp_68 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_69 = Rc::new(RefCell::new(Box::<[_]>::from([4, 2, 8,]))))
                            .decay(),
                        3
                    )))
                );
                max_41(ParameterObject::bind(__tmp_68.as_pointer()))
            },
            ({
                temporary!(__tmp_70 = Rc::new(RefCell::new(15)));
                temporary!(__tmp_71 = Rc::new(RefCell::new(0)));
                temporary!(__tmp_72 = Rc::new(RefCell::new(10)));
                clamp_42(
                    LvalueRef::bind(__tmp_70.as_pointer()),
                    LvalueRef::bind(__tmp_71.as_pointer()),
                    LvalueRef::bind(__tmp_72.as_pointer()),
                )
            })
            .const_cast()
            .read()
        )
    };
    printf!(b"%d %d\n", { gcd_43(12, 18,) }, { lcm_44(4, 6,) });
    object!(
        mm,
        (
            Value<RandomAccessIterator<i32>>,
            Value<RandomAccessIterator<i32>>
        ),
        |mm| {
            temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_73 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_74 = Rc::new(RefCell::new((*a.borrow()).end())));
                minmax_element_45(
                    mm.clone(),
                    ParameterObject::bind(__tmp_73.as_pointer()),
                    ParameterObject::bind(__tmp_74.as_pointer()),
                )
            }
        }
    );
    printf!(
        b"%d %d\n",
        (Indirection::indirection(({ (*mm.borrow()).0.as_pointer() }).bind_lvalue_const()))
            .as_pointer()
            .read(),
        (Indirection::indirection(({ (*mm.borrow()).1.as_pointer() }).bind_lvalue_const()))
            .as_pointer()
            .read()
    );
    {
        temporary!(__tmp_75: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                temporary!(__tmp_75 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_76 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_77 = Rc::new(RefCell::new((b).begin())));
                inner_product_46(
                    ParameterObject::bind(__tmp_75.as_pointer()),
                    ParameterObject::bind(__tmp_76.as_pointer()),
                    ParameterObject::bind(__tmp_77.as_pointer()),
                    0,
                )
            },
            ({
                temporary!(__tmp_78 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_79 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_80 = Rc::new(RefCell::new((b).begin())));
                equal_47(
                    ParameterObject::bind(__tmp_78.as_pointer()),
                    ParameterObject::bind(__tmp_79.as_pointer()),
                    ParameterObject::bind(__tmp_80.as_pointer()),
                )
            }) as i32,
            ({
                temporary!(__tmp_81 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_82 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_83 = Rc::new(RefCell::new(5)));
                binary_search_48(
                    ParameterObject::bind(__tmp_81.as_pointer()),
                    ParameterObject::bind(__tmp_82.as_pointer()),
                    LvalueRef::bind(__tmp_83.as_pointer()),
                )
            }) as i32
        )
    };
    object!(
        er,
        (
            Value<RandomAccessIterator<i32>>,
            Value<RandomAccessIterator<i32>>
        ),
        |er| {
            temporary!(__tmp_84: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_84 = Rc::new(RefCell::new((*o.borrow()).begin())));
                temporary!(__tmp_85 = Rc::new(RefCell::new((*o.borrow()).end())));
                temporary!(__tmp_86 = Rc::new(RefCell::new(7)));
                equal_range_49(
                    er.clone(),
                    ParameterObject::bind(__tmp_84.as_pointer()),
                    ParameterObject::bind(__tmp_85.as_pointer()),
                    LvalueRef::bind(__tmp_86.as_pointer()),
                )
            }
        }
    );
    {
        temporary!(__tmp_87: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_87,
                    Constructor::construct(
                        __tmp_87.as_pointer(),
                        (({ (*er.borrow()).0.as_pointer() }).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_88,
                    Constructor::construct(
                        __tmp_88.as_pointer(),
                        (({ (*er.borrow()).1.as_pointer() }).bind_lvalue_const(),)
                    )
                );
                distance_50(
                    ParameterObject::bind(__tmp_87.as_pointer()),
                    ParameterObject::bind(__tmp_88.as_pointer()),
                )
            }) as i32
        )
    };
    object!(
        mp,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        temporary!(__tmp_89: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_89 = Rc::new(RefCell::new(1 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_5 ( LvalueRef::bind(mp .as_pointer() ) , RvalueRef ::bind ( __tmp_89.as_pointer() ) , ) }   ).as_pointer() .write( 2 )
    };
    {
        temporary!(__tmp_90: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (  { temporary!(__tmp_90 = Rc::new(RefCell::new(5 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_5 ( LvalueRef::bind(mp .as_pointer() ) , RvalueRef ::bind ( __tmp_90.as_pointer() ) , ) }   ).as_pointer() .write( 6 )
    };
    let mi: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> = Rc::new(
        RefCell::new({
            find_if_51(
                {
                    std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(mp .as_pointer() , __base) ) , )
                },
                {
                    std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(field_ptr!(mp .as_pointer() , __base) ) , )
                },
                {
                    FnPtr::<fn(LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> bool>::new(
                        |p: LvalueRef<Const<(Value<i32>, Value<i32>)>>| -> bool {
                            {
                                let p = p.const_cast();
                                return (*(*p.upgrade().deref()).1.borrow()) == 6;
                            }
                        },
                    )
                },
            )
        }),
    );
    printf!(
        b"%d\n",
        *(*({
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(mi.as_pointer()),
            )
        })
        .upgrade()
        .deref())
        .0
        .borrow()
    );
    {
        temporary!(__tmp_91: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" ,  *(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_91 = Rc::new(RefCell::new(  { next_52 (   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(mp .as_pointer() , __base) ) , ) }   , 1_isize , ) }   )))) , ) } ) .upgrade().deref()   ).1.borrow()  )
    };
    object!(f, CxxVector<i32>, |f| CxxVector::construct(
        f.clone(),
        (4_usize,)
    ));
    {
        temporary!(__tmp_92: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_93: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_92 = Rc::new(RefCell::new((*f.borrow()).begin())));
                temporary!(__tmp_93 = Rc::new(RefCell::new(9)));
                fill_n_53(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_92.as_pointer()),
                    2,
                    LvalueRef::bind(__tmp_93.as_pointer()),
                )
            };
        }
    };
    let g: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_95: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_96: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_94, {
                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                Addition::addition(
                    __tmp_94.as_pointer(),
                    (temporary!(__tmp_95 = Rc::new(RefCell::new((*f.borrow()).begin()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_96 = Rc::new(RefCell::new((*f.borrow()).end())));
            generate_54(
                ParameterObject::bind(__tmp_94.as_pointer()),
                ParameterObject::bind(__tmp_96.as_pointer()),
                lambda!(
                    {
                        let g: Ptr<i32> = g.as_pointer();
                    },
                    || -> i32 {
                        return g.with_mut(|__v| __v.prefix_inc().clone());
                    }
                ),
            )
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"fg"),
            LvalueRef::bind(f.as_pointer()),
        )
    };
    {
        temporary!(__tmp_97: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_97 = Rc::new(RefCell::new((*f.borrow()).begin())));
                temporary!(__tmp_98 = Rc::new(RefCell::new((*f.borrow()).end())));
                temporary!(__tmp_99 = Rc::new(RefCell::new((*f.borrow()).begin())));
                partial_sum_55(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_97.as_pointer()),
                    ParameterObject::bind(__tmp_98.as_pointer()),
                    ParameterObject::bind(__tmp_99.as_pointer()),
                )
            };
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"ps"),
            LvalueRef::bind(f.as_pointer()),
        )
    };
    {
        temporary!(__tmp_100: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_100 = Rc::new(RefCell::new((*f.borrow()).begin())));
                temporary!(__tmp_101 = Rc::new(RefCell::new((*f.borrow()).end())));
                is_sorted_56(
                    ParameterObject::bind(__tmp_100.as_pointer()),
                    ParameterObject::bind(__tmp_101.as_pointer()),
                )
            }) as i32
        )
    };
    {
        temporary!(__tmp_102: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_102 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_103, {
                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                Addition::addition(
                    __tmp_103.as_pointer(),
                    (temporary!(__tmp_104 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_105 = Rc::new(RefCell::new((*v.borrow()).end())));
            nth_element_57(
                ParameterObject::bind(__tmp_102.as_pointer()),
                ParameterObject::bind(__tmp_103.as_pointer()),
                ParameterObject::bind(__tmp_105.as_pointer()),
            )
        }
    };
    printf!(b"%d\n", ({ (*v.borrow()).element(2_usize) }).read());
    {
        temporary!(__tmp_106: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_106 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_107 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_108 = Rc::new(RefCell::new((b).begin())));
                swap_ranges_58(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_106.as_pointer()),
                    ParameterObject::bind(__tmp_107.as_pointer()),
                    ParameterObject::bind(__tmp_108.as_pointer()),
                )
            };
        }
    };
    {
        pr_18(
            Ptr::<i8>::from_string_literal(b"sr"),
            LvalueRef::bind(a.as_pointer()),
        )
    };
    {
        temporary!(__tmp_109: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_110: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_111: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_112: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_109 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_110 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_111 = Rc::new(RefCell::new((b).begin())));
                temporary!(__tmp_112 = Rc::new(RefCell::new((b).end())));
                lexicographical_compare_59(
                    ParameterObject::bind(__tmp_109.as_pointer()),
                    ParameterObject::bind(__tmp_110.as_pointer()),
                    ParameterObject::bind(__tmp_111.as_pointer()),
                    ParameterObject::bind(__tmp_112.as_pointer()),
                )
            }) as i32
        )
    };
    return 0;
}
pub fn advance_by_60(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
    _a2: BidirectionalIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind((it).clone()),
            );
        }
        n.prefix_dec();
    }
    'loop_: while n < 0_i64 {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_dec_8(
                LvalueRef::bind((it).clone()),
            );
        }
        n.prefix_inc();
    }
}
pub fn advance_by_61(
    it: LvalueRef<RandomAccessIterator<i32>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_62(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_61(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_63(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_60(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag)
    };
}
pub fn distance_between_64(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_50(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_113: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_114: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_113,
                Constructor::construct(
                    __tmp_113.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_114,
                Constructor::construct(
                    __tmp_114.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_64(
                ParameterObject::bind(__tmp_113.as_pointer()),
                ParameterObject::bind(__tmp_114.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn next_52(
    it: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    mut n: isize,
) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    let it: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> =
        Rc::new(RefCell::new(it));
    {
        advance_63(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn find_if_33(
    __return: Ptr<RandomAccessIterator<P>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<P>>) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_if_51(
    first: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    last: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    pred: FnPtr<fn(LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> bool>,
) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    let first: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> =
        Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> =
        Rc::new(RefCell::new(last));
    let pred: Value<FnPtr<fn(LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> bool>> =
        Rc::new(RefCell::new(pred));
    'loop_: while ({
        operator_ne_16(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            ({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_deref(
                    LvalueRef::bind(first.as_pointer()),
                )
            })
            .as_pointer(),
        ))
    })) {
        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
            LvalueRef::bind(first.as_pointer()),
        );
    }
    return (*first.borrow()).clone();
}
pub fn count_38(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    value: LvalueRef<Const<i8>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()) as i32
            } == { (value.read()) as i32 }
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn equal_47(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                == ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                return false;
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return true;
}
pub fn copy_if_30(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    pred: FnPtr<fn(i32) -> bool>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                (*pred.borrow()).call(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read(),
                )
            } {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(out.as_pointer()),
                );
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn iter_swap_65(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn iter_swap_66(mut a: Ptr<i32>, mut b: Ptr<i32>) {
    swap(((a).clone()).bind_lvalue(), ((b).clone()).bind_lvalue());
}
pub fn iter_swap_67(
    a: ParameterObject<RandomAccessIterator<i8>>,
    b: ParameterObject<RandomAccessIterator<i8>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn swap_ranges_58(
    __return: Ptr<RandomAccessIterator<i32>>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_115: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_116: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_115,
                        Constructor::construct(
                            __tmp_115.as_pointer(),
                            (((first1).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_116,
                        Constructor::construct(
                            __tmp_116.as_pointer(),
                            (((first2).clone()).bind_lvalue_const(),)
                        )
                    );
                    iter_swap_65(
                        ParameterObject::bind(__tmp_115.as_pointer()),
                        ParameterObject::bind(__tmp_116.as_pointer()),
                    )
                }
            };
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first2).clone()).bind_rvalue(),));
    return;
}
pub fn replace_37(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    old_value: LvalueRef<Const<i8>>,
    new_value: LvalueRef<Const<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let old_value = old_value.const_cast();
    let new_value = new_value.const_cast();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()) as i32
            } == { (old_value.read()) as i32 }
            {
                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .write(new_value.read());
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn fill_n_53(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut n: i32,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let value = value.const_cast();
    {
        let mut i: i64 = n as i64;
        'loop_: while i > 0_i64 {
            'for_body: {
                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .write(value.read());
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
            i.prefix_dec();
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn generate_54(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    gen_: FnPtr<fn() -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let gen_: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(gen_));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = { (*gen_.borrow()).call() };
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn remove_if_35(
    __return: Ptr<RandomAccessIterator<P>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<P>>) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<P>, |out| Constructor::construct(
        out.clone(),
        (((first).clone()).bind_lvalue_const(),)
    ));
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                (*pred.borrow()).call(LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ))
            }) {
                assign!(
                    *(Indirection::indirection((out.as_pointer()).bind_lvalue_const()))
                        .as_pointer() = RvalueRef(
                        *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                    )
                );
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn reverse_68(mut first: Ptr<i32>, mut last: Ptr<i32>) {
    'loop_: while { (first).clone() } != { (last).clone() } {
        last.prefix_dec();
        if { (first).clone() } == { (last).clone() } {
            return;
        }
        ({ iter_swap_66((first).clone(), (last).clone()) });
        first.prefix_inc();
    }
}
pub fn reverse_36(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
        if Cpp17EqualityComparable::is_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            return;
        }
        {
            temporary!(__tmp_117: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_118: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_117,
                    Constructor::construct(
                        __tmp_117.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_118,
                    Constructor::construct(
                        __tmp_118.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                iter_swap_67(
                    ParameterObject::bind(__tmp_117.as_pointer()),
                    ParameterObject::bind(__tmp_118.as_pointer()),
                )
            }
        };
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn rotate_20(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((middle).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal(
        ((middle).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(write, RandomAccessIterator<i32>, |write| {
        Constructor::construct(write.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    object!(next_read, RandomAccessIterator<i32>, |next_read| {
        Constructor::construct(next_read.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    {
        object!(read, RandomAccessIterator<i32>, |read| {
            Constructor::construct(read.clone(), (((middle).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (read.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (write.as_pointer()).bind_lvalue_const(),
                    (next_read.as_pointer()).bind_lvalue_const(),
                ) {
                    CopyAssignable::copy_assign(
                        (next_read.as_pointer()).bind_lvalue(),
                        (read.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                {
                    temporary!(__tmp_119: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_120: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_119,
                            Constructor::construct(
                                __tmp_119.as_pointer(),
                                ((write.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_120,
                            Constructor::construct(
                                __tmp_120.as_pointer(),
                                ((read.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_65(
                            ParameterObject::bind(__tmp_119.as_pointer()),
                            ParameterObject::bind(__tmp_120.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue()).as_pointer();
            }
            PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    object!(result, RandomAccessIterator<i32>, |result| {
        Constructor::construct(result.clone(), ((write.as_pointer()).bind_lvalue_const(),))
    });
    'loop_: while NotEqualComparable::is_not_equal(
        (write.as_pointer()).bind_lvalue_const(),
        (next_read.as_pointer()).bind_lvalue_const(),
    ) {
        object!(next_middle, RandomAccessIterator<i32>, |next_middle| {
            Constructor::construct(
                next_middle.clone(),
                ((next_read.as_pointer()).bind_lvalue_const(),),
            )
        });
        CopyAssignable::copy_assign(
            (next_read.as_pointer()).bind_lvalue(),
            (write.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        {
            object!(read, RandomAccessIterator<i32>, |read| {
                Constructor::construct(
                    read.clone(),
                    ((next_middle.as_pointer()).bind_lvalue_const(),),
                )
            });
            'loop_: while NotEqualComparable::is_not_equal(
                (read.as_pointer()).bind_lvalue_const(),
                ((last).clone()).bind_lvalue_const(),
            ) {
                'for_body: {
                    if Cpp17EqualityComparable::is_equal(
                        (write.as_pointer()).bind_lvalue_const(),
                        (next_read.as_pointer()).bind_lvalue_const(),
                    ) {
                        CopyAssignable::copy_assign(
                            (next_read.as_pointer()).bind_lvalue(),
                            (read.as_pointer()).bind_lvalue_const(),
                        )
                        .as_pointer();
                    }
                    {
                        temporary!(__tmp_121: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_122: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_121,
                                Constructor::construct(
                                    __tmp_121.as_pointer(),
                                    ((write.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_122,
                                Constructor::construct(
                                    __tmp_122.as_pointer(),
                                    ((read.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_65(
                                ParameterObject::bind(__tmp_121.as_pointer()),
                                ParameterObject::bind(__tmp_122.as_pointer()),
                            )
                        }
                    };
                    PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue())
                        .as_pointer();
                }
                PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
    }
    Constructor::construct(
        __return.clone(),
        ((result.as_pointer()).bind_lvalue_const(),),
    );
    return;
}
pub fn partition_21(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: FnPtr<fn(i32) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && ({
        pred.call(
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read(),
        )
    }) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
        it.clone(),
        (((first).clone()).bind_lvalue_const(),)
    ));
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                pred.call(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read(),
                )
            } {
                {
                    temporary!(__tmp_123: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_124: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_123,
                            Constructor::construct(
                                __tmp_123.as_pointer(),
                                (((first).clone()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_124,
                            Constructor::construct(
                                __tmp_124.as_pointer(),
                                ((it.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_65(
                            ParameterObject::bind(__tmp_123.as_pointer()),
                            ParameterObject::bind(__tmp_124.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn partition_halves_69(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: LvalueRef<FnPtr<fn(i32) -> bool>>,
    mut n: i64,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred = pred.as_pointer();
    if n == 1_i64 {
        Constructor::construct(
            __return.clone(),
            ((if {
                (pred.read()).call(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read(),
                )
            } {
                (last).clone()
            } else {
                (first).clone()
            })
            .bind_lvalue_const(),),
        );
        return;
    }
    object!(middle, RandomAccessIterator<i32>, |middle| {
        Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    {
        advance_62(LvalueRef::bind(middle.as_pointer()), n / 2_i64)
    };
    object!(begin, RandomAccessIterator<i32>, |begin| {
        temporary!(__tmp_125: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_126: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_125,
                Constructor::construct(
                    __tmp_125.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_126,
                Constructor::construct(
                    __tmp_126.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            partition_halves_69(
                begin.clone(),
                ParameterObject::bind(__tmp_125.as_pointer()),
                ParameterObject::bind(__tmp_126.as_pointer()),
                LvalueRef::bind((pred).clone()),
                n / 2_i64,
            )
        }
    });
    object!(end, RandomAccessIterator<i32>, |end| {
        temporary!(__tmp_127: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_128: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_127,
                Constructor::construct(
                    __tmp_127.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_128,
                Constructor::construct(
                    __tmp_128.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            partition_halves_69(
                end.clone(),
                ParameterObject::bind(__tmp_127.as_pointer()),
                ParameterObject::bind(__tmp_128.as_pointer()),
                LvalueRef::bind((pred).clone()),
                n - (n / 2_i64),
            )
        }
    });
    {
        temporary!(__tmp_129: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_130: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_131: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_129,
                Constructor::construct(
                    __tmp_129.as_pointer(),
                    ((begin.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_130,
                Constructor::construct(
                    __tmp_130.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_131,
                Constructor::construct(
                    __tmp_131.as_pointer(),
                    ((end.as_pointer()).bind_lvalue_const(),)
                )
            );
            rotate_20(
                __return.clone(),
                ParameterObject::bind(__tmp_129.as_pointer()),
                ParameterObject::bind(__tmp_130.as_pointer()),
                ParameterObject::bind(__tmp_131.as_pointer()),
            )
        }
    };
    return;
}
pub fn stable_partition_22(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: FnPtr<fn(i32) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_132: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_133: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_134: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_135: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_132,
                Constructor::construct(
                    __tmp_132.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_133,
                Constructor::construct(
                    __tmp_133.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            partition_halves_69(
                __return.clone(),
                ParameterObject::bind(__tmp_132.as_pointer()),
                ParameterObject::bind(__tmp_133.as_pointer()),
                LvalueRef::bind(pred.as_pointer()),
                ({
                    temporary!(
                        __tmp_134,
                        Constructor::construct(
                            __tmp_134.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_135,
                        Constructor::construct(
                            __tmp_135.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_50(
                        ParameterObject::bind(__tmp_134.as_pointer()),
                        ParameterObject::bind(__tmp_135.as_pointer()),
                    )
                }) as i64,
            )
        }
    };
    return;
}
pub fn is_sorted_until_70(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
            {
                Constructor::construct(__return.clone(), ((next.as_pointer()).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_sorted_56(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_137: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_136: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_136, {
                temporary!(
                    __tmp_137,
                    Constructor::construct(
                        __tmp_137.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_138,
                    Constructor::construct(
                        __tmp_138.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                is_sorted_until_70(
                    __tmp_136.as_pointer(),
                    ParameterObject::bind(__tmp_137.as_pointer()),
                    ParameterObject::bind(__tmp_138.as_pointer()),
                )
            }))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn lower_bound_71(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_139: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_140: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_139,
                Constructor::construct(
                    __tmp_139.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_140,
                Constructor::construct(
                    __tmp_140.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_50(
                ParameterObject::bind(__tmp_139.as_pointer()),
                ParameterObject::bind(__tmp_140.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<i32>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_62(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if {
            (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read()
        } < { value.read() }
        {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn upper_bound_72(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_141: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_142: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_141,
                Constructor::construct(
                    __tmp_141.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_142,
                Constructor::construct(
                    __tmp_142.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_50(
                ParameterObject::bind(__tmp_141.as_pointer()),
                ParameterObject::bind(__tmp_142.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<i32>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_62(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if { value.read() } < {
            (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read()
        } {
            n = half;
        } else {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= half + 1_isize;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn equal_range_49(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    __return .write ( { temporary!(__tmp_143: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_144: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_145: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_146: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new( { let __v: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { temporary!(__tmp_143, Constructor::construct( __tmp_143.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_144, Constructor::construct( __tmp_144.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); lower_bound_71 ( __v.as_pointer() , ParameterObject::bind(__tmp_143.as_pointer()) , ParameterObject::bind(__tmp_144.as_pointer()) , LvalueRef ::bind ( (value ).clone() ) , ) }   ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( { let __v: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { temporary!(__tmp_145, Constructor::construct( __tmp_145.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_146, Constructor::construct( __tmp_146.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); upper_bound_72 ( __v.as_pointer() , ParameterObject::bind(__tmp_145.as_pointer()) , ParameterObject::bind(__tmp_146.as_pointer()) , LvalueRef ::bind ( (value ).clone() ) , ) }   ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  ))) } ) ;
    return;
}
pub fn binary_search_48(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, RandomAccessIterator<i32>, |it| {
        temporary!(__tmp_147: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_148: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_147,
                Constructor::construct(
                    __tmp_147.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_148,
                Constructor::construct(
                    __tmp_148.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_71(
                it.clone(),
                ParameterObject::bind(__tmp_147.as_pointer()),
                ParameterObject::bind(__tmp_148.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({ value.read() } < {
        (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read()
    }));
}
pub fn merge_29(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            ((first1).clone()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            ((first2).clone()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        )) && (((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(out.as_pointer()),
        );
    }
    return (*out.borrow()).clone();
}
pub fn set_union_27(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            ((first1).clone()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            ((first2).clone()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        )) && (((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        } else {
            if (NotEqualComparable::is_not_equal(
                ((first2).clone()).bind_lvalue_const(),
                ((last2).clone()).bind_lvalue_const(),
            )) && (!(((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())))
            {
                PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(out.as_pointer()),
        );
    }
    return (*out.borrow()).clone();
}
pub fn set_intersection_28(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        if ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
        {
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        } else if ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
        {
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
    }
    return (*out.borrow()).clone();
}
pub fn heap_rise_73(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<i32>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            ({
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read())
        } < { value.read() })
        {
            break;
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        hole = parent;
    }
    {
        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
        Subscripting::subscripting(
            ((first).clone()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    }
    .write(value.read());
}
pub fn heap_rise_74(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<P>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            P::operator_lt(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = parent;
    }
    assign!(
        *{
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        } = RvalueRef(value)
    );
}
pub fn heap_adjust_75(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<i32>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if ({
            let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .read())
            < ({
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read())
        {
            child.prefix_dec();
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_149: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_149,
                Constructor::construct(
                    __tmp_149.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_73(
                ParameterObject::bind(__tmp_149.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
            )
        }
    };
}
pub fn heap_adjust_76(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<P>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            P::operator_lt(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        } {
            child.prefix_dec();
        }
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_150: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_150,
                Constructor::construct(
                    __tmp_150.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_74(
                ParameterObject::bind(__tmp_150.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
            )
        }
    };
}
pub fn push_heap_24(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<i32> = Rc::new(RefCell::new(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        ));
        {
            temporary!(__tmp_151: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_151,
                    Constructor::construct(
                        __tmp_151.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_73(
                    ParameterObject::bind(__tmp_151.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                )
            }
        };
    }
}
pub fn pop_heap_25(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<i32> = Rc::new(RefCell::new(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        ));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        {
            temporary!(__tmp_152: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_152,
                    Constructor::construct(
                        __tmp_152.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_75(
                    ParameterObject::bind(__tmp_152.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                )
            }
        };
    }
}
pub fn pop_heap_77(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        object!(
            value,
            P::constructor_3(RvalueRef::bind({
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }))
        );
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        {
            temporary!(__tmp_153: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_153,
                    Constructor::construct(
                        __tmp_153.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_76(
                    ParameterObject::bind(__tmp_153.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                )
            }
        };
    }
}
pub fn make_heap_23(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = n / 2_isize;
        'loop_: while i > 0_isize {
            i.prefix_dec();
            let value: Value<i32> = Rc::new(RefCell::new(
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }
                .read(),
            ));
            {
                temporary!(__tmp_154: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_154,
                        Constructor::construct(
                            __tmp_154.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_75(
                        ParameterObject::bind(__tmp_154.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                    )
                }
            };
        }
    }
}
pub fn make_heap_78(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = n / 2_isize;
        'loop_: while i > 0_isize {
            i.prefix_dec();
            object!(
                value,
                P::constructor_3(RvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }))
            );
            {
                temporary!(__tmp_155: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_155,
                        Constructor::construct(
                            __tmp_155.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_76(
                        ParameterObject::bind(__tmp_155.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                    )
                }
            };
        }
    }
}
pub fn sort_heap_26(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize
    {
        'for_body: {
            {
                temporary!(__tmp_156: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_157: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_156,
                        Constructor::construct(
                            __tmp_156.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_157,
                        Constructor::construct(
                            __tmp_157.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_25(
                        ParameterObject::bind(__tmp_156.as_pointer()),
                        ParameterObject::bind(__tmp_157.as_pointer()),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_heap_79(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize
    {
        'for_body: {
            {
                temporary!(__tmp_158: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_159: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_158,
                        Constructor::construct(
                            __tmp_158.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_159,
                        Constructor::construct(
                            __tmp_159.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_77(
                        ParameterObject::bind(__tmp_158.as_pointer()),
                        ParameterObject::bind(__tmp_159.as_pointer()),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_32(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_160: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_161: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_160,
                Constructor::construct(
                    __tmp_160.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_161,
                Constructor::construct(
                    __tmp_161.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new((*comp.borrow()).copy_from()))).as_pointer())
                .bind_parameter_object(),
        )
    };
}
pub fn partial_sort_34(
    first: ParameterObject<RandomAccessIterator<P>>,
    middle: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_162: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_163: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_162,
                Constructor::construct(
                    __tmp_162.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_163,
                Constructor::construct(
                    __tmp_163.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            make_heap_78(
                ParameterObject::bind(__tmp_162.as_pointer()),
                ParameterObject::bind(__tmp_163.as_pointer()),
            )
        }
    };
    {
        object!(it, RandomAccessIterator<P>, |it| Constructor::construct(
            it.clone(),
            (((middle).clone()).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    P::operator_lt(
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    object!(
                        value,
                        P::constructor_3(RvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer()
                        ))
                    );
                    assign!(
                        *(Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                            .as_pointer() = RvalueRef(
                            *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer()
                        )
                    );
                    {
                        temporary!(__tmp_164: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_164,
                                Constructor::construct(
                                    __tmp_164.as_pointer(),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            heap_adjust_76(
                                ParameterObject::bind(__tmp_164.as_pointer()),
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((middle).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((first).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_165: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_166: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_165,
                Constructor::construct(
                    __tmp_165.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_166,
                Constructor::construct(
                    __tmp_166.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            sort_heap_79(
                ParameterObject::bind(__tmp_165.as_pointer()),
                ParameterObject::bind(__tmp_166.as_pointer()),
            )
        }
    };
}
pub fn nth_element_57(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let nth = nth.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_167: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_168: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_167,
                Constructor::construct(
                    __tmp_167.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_168,
                Constructor::construct(
                    __tmp_168.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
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
}
pub fn min_40(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = list.as_pointer();
    let mut result: Ptr<i32> = { (*list.upgrade().deref()).begin() };
    {
        let mut it: Ptr<i32> = { (*list.upgrade().deref()).begin() };
        'loop_: while { (it).clone() } != { { (*list.upgrade().deref()).end() } } {
            'for_body: {
                if { it.read() } < { result.read() } {
                    result = (it).clone();
                }
            }
            it.prefix_inc();
        }
    }
    return result.read();
}
pub fn max_41(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = list.as_pointer();
    let mut result: Ptr<i32> = { (*list.upgrade().deref()).begin() };
    {
        let mut it: Ptr<i32> = { (*list.upgrade().deref()).begin() };
        'loop_: while { (it).clone() } != { { (*list.upgrade().deref()).end() } } {
            'for_body: {
                if { result.read() } < { it.read() } {
                    result = (it).clone();
                }
            }
            it.prefix_inc();
        }
    }
    return result.read();
}
pub fn clamp_42(
    value: LvalueRef<Const<i32>>,
    low: LvalueRef<Const<i32>>,
    high: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let value = value.const_cast();
    let low = low.const_cast();
    let high = high.const_cast();
    return LvalueRef::bind(if { value.read() } < { low.read() } {
        (low).clone()
    } else {
        if { high.read() } < { value.read() } {
            (high).clone()
        } else {
            (value).clone()
        }
    });
}
pub fn minmax_element_45(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    object!(
        low,
        RandomAccessIterator<i32>,
        |low| Constructor::construct(low.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    object!(high, RandomAccessIterator<i32>, |high| {
        Constructor::construct(high.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    if ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
        .as_pointer()
        .read())
        < ((Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
    {
        CopyAssignable::copy_assign(
            (low.as_pointer()).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
    } else {
        CopyAssignable::copy_assign(
            (high.as_pointer()).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
    }
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            object!(next, RandomAccessIterator<i32>, |next| {
                Constructor::construct(next.clone(), (((first).clone()).bind_lvalue_const(),))
            });
            PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
            if Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                ((last).clone()).bind_lvalue_const(),
            ) {
                if ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read())
                {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                } else if !(((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()))
                {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                break 'loop_;
            }
            if ((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
            {
                if ((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read())
                {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !(((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()))
                {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            } else {
                if ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read())
                {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !(((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()))
                {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((
        Rc::new(RefCell::new({ (*low.borrow()).clone() })),
        Rc::new(RefCell::new({ (*high.borrow()).clone() })),
    ));
    return;
}
pub fn lexicographical_compare_59(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                ((first1).clone()).bind_lvalue_const(),
                ((last1).clone()).bind_lvalue_const(),
            )) || (((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                return true;
            }
            if ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
            {
                return false;
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return false;
}
pub fn next_permutation_31(mut first: Ptr<i32>, mut last: Ptr<i32>) -> bool {
    if { (first).clone() } == { (last).clone() } {
        return false;
    }
    let mut i: Ptr<i32> = (last).clone();
    i.prefix_dec();
    'loop_: while { (i).clone() } != { (first).clone() } {
        let mut next: Ptr<i32> = (i).clone();
        i.prefix_dec();
        if { i.read() } < { next.read() } {
            let mut j: Ptr<i32> = (last).clone();
            j.prefix_dec();
            'loop_: while !({ i.read() } < { j.read() }) {
                j.prefix_dec();
            }
            ({ iter_swap_66((i).clone(), (j).clone()) });
            {
                reverse_68((next).clone(), (last).clone())
            };
            return true;
        }
    }
    ({ reverse_68((first).clone(), (last).clone()) });
    return false;
}
pub fn accumulate_39(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    init: ParameterObject<Vec<i8>>,
    op: FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<P>>)>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let init = init.as_pointer();
    let op: Value<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<P>>)>> =
        Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_170: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_169: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init.write(
                        (temporary!(__tmp_169, {
                            temporary!(
                                __tmp_170 = Rc::new(RefCell::new(
                                    init.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                                ))
                            );
                            (*op.borrow()).call(
                                __tmp_169.as_pointer(),
                                ParameterObject::bind(__tmp_170.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        }))
                        .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                    );
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
pub fn inner_product_46(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) -> i32 {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            init = init
                + (((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    * ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()));
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn partial_sum_55(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
        return;
    }
    let mut sum: i32 = (Indirection::indirection(((first).clone()).bind_lvalue_const()))
        .as_pointer()
        .read();
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write(sum);
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = sum
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(sum);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn gcd_43(mut m: i32, mut n: i32) -> i32 {
    let mut a: i32 = if m < 0 { -(m as i32) } else { m as i32 };
    let mut b: i32 = if n < 0 { -(n as i32) } else { n as i32 };
    'loop_: while b != 0 {
        let mut rest: i32 = a % b;
        a = b;
        b = rest;
    }
    return a;
}
pub fn lcm_44(mut m: i32, mut n: i32) -> i32 {
    if (m == 0) || (n == 0) {
        return 0;
    }
    let mut a: i32 = if m < 0 { -(m as i32) } else { m as i32 };
    let mut b: i32 = if n < 0 { -(n as i32) } else { n as i32 };
    return (a / ({ gcd_43(a, b) })) * b;
}
pub fn allocator_allocate_80(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_81(
    self_: LvalueRef<CxxAllocator<P>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<P> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<P> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_82(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_83(_a0: LvalueRef<Const<CxxAllocator<P>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_construct_84(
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
pub fn allocator_construct_85(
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
pub fn allocator_construct_86(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: Ptr<P>,
    args: LvalueRef<Const<P>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<P>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_87(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_88(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: Ptr<P>,
    args: RvalueRef<P>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<P>();
        P::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_destroy_89(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_90(_a0: LvalueRef<CxxAllocator<P>>, mut object: Ptr<P>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        P::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
