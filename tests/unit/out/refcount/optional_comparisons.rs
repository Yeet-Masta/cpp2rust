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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Value<std_optional_int_>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Value<std_optional_int_>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_optional_int__ {}
impl std_less_std_optional_int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_optional_int_>>,
        b: LvalueRef<Const<std_optional_int_>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_lt_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_1: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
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
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
    args: LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
    mut object: Ptr<
        std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
    >,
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
pub fn __cpp2rust_copied_5(
    __return: Ptr<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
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
pub struct std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__ {}
impl std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__ {
    pub fn key(
        value: LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
    ) -> LvalueRef<Const<std_optional_int_>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_:
        Ptr<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: RvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<std_optional_int_>, Value<Vec<i8>>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_tree_next_12(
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
pub fn __cpp2rust_tree_previous_13(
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
pub fn __cpp2rust_tree_replace_14(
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
pub fn __cpp2rust_tree_rotate_left_15(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_14((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_16(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_14((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_17(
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
                    __cpp2rust_tree_rotate_left_15((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_16((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_16((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_15((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl
    std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_
{
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , value) ) ;
    }    pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >{
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_12(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_{
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_12(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Value<std_optional_int_>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Value<std_optional_int_>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_18(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_optional_int__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<std_optional_int_>, Value<Vec<i8>>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_optional_int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::insert_43_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_5 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_>, Value<bool>) > , value: LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ , value: LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_0: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_0,   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_0.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_optional_int_ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__lower_bound_81_class_std_optional_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_18 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_optional_int_ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_13 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_17 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ =   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_3: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_3,   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_3.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > , mut last : Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_77_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_optional_int___std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_optional_int__,
}
impl std_map_std_optional_int___std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ , }
impl std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<std_optional_int_>, Value<Vec<i8>>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
pub fn __cpp2rust_construct_19(object: LvalueRef<Vec<i8>>, args: RvalueRef<Ptr<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (args.read()).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
thread_local!(
    pub static nullopt_20: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_Id_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<Id>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_Id__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__22: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_Id_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_Id__true_,
}
impl std_optional_Id_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_Id__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Id>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_21::value_(field_ptr!(field_ptr!(this, __base), anon_21))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
}
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__24: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_10::value_(field_ptr!(field_ptr!(this, __base), anon_10))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn value_or_34_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let other = other.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            return anon_10::value_(field_ptr!(field_ptr!(this, __base), anon_10)).read();
        }
        return (other.read()) as i32;
    }
}
thread_local!(
    static trivial__27: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_optional_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_cpp2rust_optional_storage_std_basic_string_char___false_,
}
impl std_optional_std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(field_ptr!(
            this, __base
        ));
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone(),
            ));
        }
    }
    pub fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone(),
        );
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn operator_assign_17_const_char_ptr_0(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_const_char_ptr_>,
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if !({ std_optional_const_char_ptr_::has_value(LvalueRef::bind((other).clone())) }) {
            {
                std_optional_std_basic_string_char__::reset(LvalueRef::bind(this.clone()))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            {
                let mut __tmp_5 = {
                    ({
                        std_optional_const_char_ptr_::operator_deref_26(RvalueRef::bind(
                            (other).clone(),
                        ))
                    })
                    .as_pointer()
                    .read()
                };
                let __s = (__tmp_5).to_c_bytes();
                anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
        } else {
            {
                std_optional_std_basic_string_char__::construct_36_const_char_ptr(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        ({
                            std_optional_const_char_ptr_::operator_deref_26(RvalueRef::bind(
                                (other).clone(),
                            ))
                        })
                        .as_pointer(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    fn construct_36_const_char_ptr(this: LvalueRef<Self>, args: RvalueRef<Ptr<i8>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_19(
                LvalueRef::bind(
                    (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl std_optional_const_char_ptr_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: Ptr<i8>) {
        std_cpp2rust_optional_storage_const_char_ptr__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_1.with(|rc| *rc.borrow()),
            (value).clone(),
        );
    }
}
thread_local!(
    static trivial__30: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_optional_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_const_char_ptr__true_,
}
impl std_optional_const_char_ptr_ {
    pub fn operator_deref_26(this: RvalueRef<Self>) -> RvalueRef<Ptr<i8>> {
        let this = this.as_pointer();
        return RvalueRef::bind(
            (anon_29::value_(field_ptr!(field_ptr!(this, __base), anon_29))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_23: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_25: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_28: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_optional_31: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_Id__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<Id>) {
        let args = args.as_pointer();
        field!(this, anon_21).write({
            let __u: Value<anon_21> =
                Rc::new(RefCell::new(<anon_21 as ZeroInitialization>::zero_init()));
            anon_21::value_(__u.as_pointer()).write(*args.upgrade().deref());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_21 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_21 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Id> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_Id__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_21: anon_21,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_Id__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_21).write({
            let __u: Value<anon_21> =
                Rc::new(RefCell::new(<anon_21 as ZeroInitialization>::zero_init()));
            anon_21::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_10).write({
            let __u: Value<anon_10> =
                Rc::new(RefCell::new(<anon_10 as ZeroInitialization>::zero_init()));
            anon_10::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_10 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_10 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_10: anon_10,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_10).write({
            let __u: Value<anon_10> =
                Rc::new(RefCell::new(<anon_10 as ZeroInitialization>::zero_init()));
            anon_10::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_26 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: Vec<i8>,
}
impl anon_26 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_26 {
    fn default() -> Self {
        <anon_26 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(32)]
    pub anon_26: anon_26,
    #[offset(32)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_26).write({
            let __u: Value<anon_26> =
                Rc::new(RefCell::new(<anon_26 as ZeroInitialization>::zero_init()));
            anon_26::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_26::value_(field_ptr!(this, anon_26))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_26)));
    }
}
impl std_cpp2rust_optional_storage_const_char_ptr__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: Ptr<i8>) {
        field!(this, anon_29).write({
            let __u: Value<anon_29> =
                Rc::new(RefCell::new(<anon_29 as ZeroInitialization>::zero_init()));
            anon_29::value_(__u.as_pointer()).write((args).clone());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_29 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_29 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Ptr<i8>> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cpp2rust_optional_storage_const_char_ptr__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_29: anon_29,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_const_char_ptr__true_ {}
impl std_optional_Id_ {}
impl std_optional_int_ {}
impl std_optional_const_char_ptr_ {}
pub fn operator_eq_52(
    a: LvalueRef<Const<std_optional_Id_>>,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) }) as i32 } == {
        ({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) }) as i32
    }) && ((!({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) }))
        || ({
            Id::operator_eq(
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_24(LvalueRef::bind((a).clone())) })
                        .const_cast(),
                ),
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_24(LvalueRef::bind((b).clone())) })
                        .const_cast(),
                ),
            )
        }));
}
pub fn operator_lt_53(
    a: LvalueRef<Const<std_optional_Id_>>,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) })
        && ((!({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) }))
            || ({
                Id::operator_lt(
                    LvalueRef::bind(
                        ({ std_optional_Id_::operator_deref_24(LvalueRef::bind((a).clone())) })
                            .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({ std_optional_Id_::operator_deref_24(LvalueRef::bind((b).clone())) })
                            .const_cast(),
                    ),
                )
            }));
}
pub fn operator_lt_0(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) })
        && ((!({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }))
            || ({
                ({ std_optional_int_::operator_deref_24(LvalueRef::bind((a).clone())) })
                    .const_cast()
                    .read()
            } < {
                ({ std_optional_int_::operator_deref_24(LvalueRef::bind((b).clone())) })
                    .const_cast()
                    .read()
            }));
}
pub fn operator_eq_54(mut _a0: std_nullopt_t, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let b = b.const_cast();
    return !({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) });
}
pub fn operator_ne_55(mut _a0: std_nullopt_t, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let b = b.const_cast();
    return { std_optional_Id_::has_value(LvalueRef::bind((b).clone())) };
}
pub fn operator_lt_56(mut _a0: std_nullopt_t, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let b = b.const_cast();
    return { std_optional_Id_::has_value(LvalueRef::bind((b).clone())) };
}
pub fn operator_gt_57(a: LvalueRef<Const<std_optional_Id_>>, mut _a1: std_nullopt_t) -> bool {
    let a = a.const_cast();
    return { std_optional_Id_::has_value(LvalueRef::bind((a).clone())) };
}
pub fn operator_eq_58(a: LvalueRef<Const<std_optional_Id_>>, b: LvalueRef<Const<Id>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) })
        && ({
            Id::operator_eq(
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_24(LvalueRef::bind((a).clone())) })
                        .const_cast(),
                ),
                LvalueRef::bind((b).clone()),
            )
        });
}
pub fn operator_eq_59(a: LvalueRef<Const<Id>>, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) })
        && ({
            Id::operator_eq(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_24(LvalueRef::bind((b).clone())) })
                        .const_cast(),
                ),
            )
        });
}
pub fn operator_ne_60(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return (!({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) }))
        || (match (({
            std_optional_std_basic_string_char__::operator_deref_24(LvalueRef::bind((a).clone()))
        })
        .const_cast(),)
        {
            (__tmp_6,) => (b).with_c_str(|__s| {
                (*__tmp_6.upgrade().deref())[..(*__tmp_6.upgrade().deref()).len().saturating_sub(1)]
                    != *__s
            }),
        });
}
pub fn operator_gt_61(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return ({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) })
        && ({
            basic_string_operator_Greater_62(
                LvalueRef::bind(
                    ({
                        std_optional_std_basic_string_char__::operator_deref_24(LvalueRef::bind(
                            (a).clone(),
                        ))
                    })
                    .const_cast(),
                ),
                (b).clone(),
            )
        });
}
pub fn operator_le_63(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (!({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) }))
        || ((*({
            std_optional_std_basic_string_char__::operator_deref_24(LvalueRef::bind((a).clone()))
        })
        .const_cast()
        .upgrade()
        .deref())
        .compare_chars((*b.upgrade().deref()).chars())
        .is_le());
}
pub fn operator_ge_64(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return ({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) })
        && ({
            basic_string_operator_GreaterEqual_65(
                LvalueRef::bind(
                    ({
                        std_optional_std_basic_string_char__::operator_deref_24(LvalueRef::bind(
                            (a).clone(),
                        ))
                    })
                    .const_cast(),
                ),
                (b).clone(),
            )
        });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Id {
    #[offset(0)]
    pub v: i32,
}
impl Id {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Id>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, v).read() } == { field!(o, v).read() };
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Id>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, v).read() } < { field!(o, v).read() };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, std_optional_Id_, |a| {
        temporary!(__tmp_7: Value<Id > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_Id_::constructor_6_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(Id { v: 1 })))),
        )
    });
    object!(b, std_optional_Id_::constructor_1());
    {
        temporary!(__tmp_16: Value<Id > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<Id > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            {
                                match (
                                    match (
                                        match (
                                            {
                                                let mut __tmp_15 = {
                                                    {
                                                        temporary!(
                                                            __tmp_16 =
                                                                Rc::new(RefCell::new(Id { v: 1 }))
                                                        );
                                                        operator_eq_58(
                                                            LvalueRef::bind(a.as_pointer()),
                                                            LvalueRef::bind(__tmp_16.as_pointer()),
                                                        )
                                                    }
                                                };
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_15));
                                                libcc2rs::cout()
                                            },
                                            {
                                                {
                                                    temporary!(
                                                        __tmp_18 =
                                                            Rc::new(RefCell::new(Id { v: 2 }))
                                                    );
                                                    operator_eq_59(
                                                        LvalueRef::bind(__tmp_18.as_pointer()),
                                                        LvalueRef::bind(a.as_pointer()),
                                                    )
                                                }
                                            },
                                        ) {
                                            (__tmp_14, mut __tmp_17) => {
                                                __tmp_14
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_17));
                                                (__tmp_14).clone()
                                            }
                                        },
                                        {
                                            {
                                                operator_lt_53(
                                                    LvalueRef::bind(b.as_pointer()),
                                                    LvalueRef::bind(a.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_13, mut __tmp_19) => {
                                            __tmp_13.with_mut(|__v: &mut Stream| __v.put(__tmp_19));
                                            (__tmp_13).clone()
                                        }
                                    },
                                    {
                                        {
                                            operator_eq_52(
                                                LvalueRef::bind(a.as_pointer()),
                                                LvalueRef::bind(b.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_12, mut __tmp_20) => {
                                        __tmp_12.with_mut(|__v: &mut Stream| __v.put(__tmp_20));
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(true));
                                    libcc2rs::cout()
                                }
                            },
                            {
                                {
                                    operator_eq_54(
                                        nullopt_20.with(|rc| *rc.borrow()),
                                        LvalueRef::bind(b.as_pointer()),
                                    )
                                }
                            },
                        ) {
                            (__tmp_11, mut __tmp_21) => {
                                __tmp_11.with_mut(|__v: &mut Stream| __v.put(__tmp_21));
                                (__tmp_11).clone()
                            }
                        },
                        {
                            {
                                operator_ne_55(
                                    nullopt_20.with(|rc| *rc.borrow()),
                                    LvalueRef::bind(a.as_pointer()),
                                )
                            }
                        },
                    ) {
                        (__tmp_10, mut __tmp_22) => {
                            __tmp_10.with_mut(|__v: &mut Stream| __v.put(__tmp_22));
                            (__tmp_10).clone()
                        }
                    },
                    {
                        {
                            operator_lt_56(
                                nullopt_20.with(|rc| *rc.borrow()),
                                LvalueRef::bind(a.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_9, mut __tmp_23) => {
                        __tmp_9.with_mut(|__v: &mut Stream| __v.put(__tmp_23));
                        (__tmp_9).clone()
                    }
                },
                {
                    {
                        operator_gt_57(
                            LvalueRef::bind(a.as_pointer()),
                            nullopt_20.with(|rc| *rc.borrow()),
                        )
                    }
                },
            ) {
                (__tmp_8, mut __tmp_24) => {
                    __tmp_8.with_mut(|__v: &mut Stream| __v.put(__tmp_24));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(m,  std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____  , |m| { temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_26: Value<Box<[ (Value<std_optional_int_>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_25: Value<CxxInitializerList<(Value<std_optional_int_>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_26, { (__tmp_26.as_pointer().decay().offset(0)).write((Rc::new(RefCell::new( { let __v: Value<std_optional_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_optional_int_::constructor_6_1(__v.as_pointer(), RvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(1 ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"one" ) ).to_c_bytes(); __bytes.push(0); __bytes}  ))) ) ;
  { pair_construct_66 ( __tmp_26.as_pointer().decay().offset(1) , LvalueRef ::bind ( nullopt_20.with(|v| v.as_pointer()) ) , Ptr::<i8 >::from_string_literal(b"none" ) , ) }   ;
} ).decay()  , 2) )))) )  });
    {
        let __begin1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )) ;
        let __end1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )) ;
        'loop_: while {
            operator_ne_18(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let __decomp_67 : Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                let k: Ptr<std_optional_int_> = {
                    (*__decomp_67.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                };
                let v: Ptr<Vec<i8>> = {
                    (*__decomp_67.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                };
                {
                    temporary!(__tmp_29: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        {
                            let mut __tmp_28 = {
                                {
                                    temporary!(__tmp_29 = Rc::new(RefCell::new(-1_i32)));
                                    std_optional_int_::value_or_34_int(
                                        LvalueRef::bind((k).clone()),
                                        RvalueRef::bind(__tmp_29.as_pointer()),
                                    )
                                }
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_28));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes(&(*v.upgrade().deref())))
                            });
                        }
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    object!(s, std_optional_std_basic_string_char__::constructor_1());
    {
        temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_32 = {
                            {
                                operator_ge_64(
                                    LvalueRef::bind(s.as_pointer()),
                                    Ptr::<i8>::from_string_literal(b"a"),
                                )
                            }
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_32));
                        libcc2rs::cout()
                    },
                    {
                        {
                            operator_ne_60(
                                LvalueRef::bind(s.as_pointer()),
                                Ptr::<i8>::from_string_literal(b"a"),
                            )
                        }
                    },
                ) {
                    (__tmp_31, mut __tmp_33) => {
                        __tmp_31.with_mut(|__v: &mut Stream| __v.put(__tmp_33));
                        (__tmp_31).clone()
                    }
                },
                {
                    {
                        temporary!(
                            __tmp_35 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        operator_le_63(
                            LvalueRef::bind(s.as_pointer()),
                            LvalueRef::bind(__tmp_35.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_30, mut __tmp_34) => {
                    __tmp_30.with_mut(|__v: &mut Stream| __v.put(__tmp_34));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_36: Value<std_optional_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_36,
                std_optional_const_char_ptr_::constructor_6_1(
                    __tmp_36.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"conv")
                )
            );
            std_optional_std_basic_string_char__::operator_assign_17_const_char_ptr_0(
                LvalueRef::bind(s.as_pointer()),
                RvalueRef::bind(__tmp_36.as_pointer()),
            )
        }
    };
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        &(*({
                            std_optional_std_basic_string_char__::operator_deref_25(
                                LvalueRef::bind(s.as_pointer()),
                            )
                        })
                        .as_pointer()
                        .upgrade()
                        .deref()),
                    ))
                });
                libcc2rs::cout()
            },
            {
                {
                    operator_gt_61(
                        LvalueRef::bind(s.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"a"),
                    )
                }
            },
        ) {
            (__tmp_37, mut __tmp_38) => {
                __tmp_37.with_mut(|__v: &mut Stream| __v.put(__tmp_38));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn pair_construct_66(
    __return: Ptr<(Value<std_optional_int_>, Value<Vec<i8>>)>,
    first: LvalueRef<Const<std_nullopt_t>>,
    second: Ptr<i8>,
) {
    let first = first.const_cast();
    {
        std_optional_int_::constructor_2((__return.clone()).with(|__p| __p.0.as_pointer()), {
            *first.upgrade().deref()
        });
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write({
            let mut __bytes = (second).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    };
    return;
}
pub fn basic_string_operator_Greater_62(a: LvalueRef<Const<Vec<i8>>>, mut b: Ptr<i8>) -> bool {
    let a = a.const_cast();
    return (*a.upgrade().deref()).compare_chars(&(b).to_c_bytes()) as i32 > 0;
}
pub fn basic_string_operator_GreaterEqual_65(a: LvalueRef<Const<Vec<i8>>>, mut b: Ptr<i8>) -> bool {
    let a = a.const_cast();
    return (*a.upgrade().deref()).compare_chars(&(b).to_c_bytes()) as i32 >= 0;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl CopyAssignable for std_optional_std_basic_string_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_1.with(|_| ());
    let _ = nullopt_20.with(|_| ());
    let _ = trivial__22.with(|_| ());
    let _ = trivial__24.with(|_| ());
    let _ = trivial__27.with(|_| ());
    let _ = trivial__30.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_23.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_25.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_28.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_31.with(|_| ());
}
