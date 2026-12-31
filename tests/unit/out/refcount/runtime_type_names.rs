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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Option_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Option_>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Option_>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Option_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Option_>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Option_>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<Option_>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<Option_>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>>,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___Option_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___Option_ {
    pub fn key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<Option_>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Option_>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Vec<i8>>, Value<Option_>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<Option_>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<i8>>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            Option_::constructor_1((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()));
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(104)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(72)]
    pub value: (Value<Vec<i8>>, Value<Option_>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<Vec<i8>>, Value<Option_>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<Option_>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_,
    > {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<Option_>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<Option_>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<Option_>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_,
            >,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<Option_>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<Option_>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Option_>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_15(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<Option_>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___struct_Option_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_14 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___struct_Option__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___struct_Option__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<Option_>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___struct_Option_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<Option_>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___Option__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___Option__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_> for std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ > ) -> Ptr< std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___>(offset_of_field!(std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___, __base))) } }
impl std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<Option_ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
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
pub struct std_default_delete_Value_ {}
impl std_default_delete_Value_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Value_>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Rc_ {}
impl std_default_delete_Rc_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Rc_>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Rc_>,
}
impl std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Rc_>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Rc_>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Rc_> =
            Rc::new(RefCell::new(<std_default_delete_Rc_>::default()));
        std_default_delete_Rc_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Value_>,
        _a1: LvalueRef<std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_>,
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
pub struct std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Value_>,
}
impl std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Value_>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Value_> =
            Rc::new(RefCell::new(<std_default_delete_Value_>::default()));
        std_default_delete_Value_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Value__std_default_delete_Value__ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Rc__std_default_delete_Rc__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Rc__std_default_delete_Rc__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Value__std_default_delete_Value__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_,
}
impl std_unique_ptr_Value__std_default_delete_Value__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Value_> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Value__std_default_delete_Value__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Value_>::null());
    }
}
impl std_unique_ptr_Rc__std_default_delete_Rc__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Rc_>) {
        std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Rc__std_default_delete_Rc__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_,
}
impl std_unique_ptr_Rc__std_default_delete_Rc__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Rc_> {
        let this = this.as_pointer();
        let mut p: Ptr<Rc_> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Rc_>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Rc__std_default_delete_Rc__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Rc_>::null());
    }
}
pub fn make_unique_16(__return: Ptr<std_unique_ptr_Rc__std_default_delete_Rc__>) {
    std_unique_ptr_Rc__std_default_delete_Rc__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Rc_ as ZeroInitialization>::zero_init());
        Rc_::constructor_1(__p.clone());
        __p
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Vec_ {
    #[offset(0)]
    pub x: f32,
    #[offset(4)]
    pub y: f32,
}
impl Vec_ {
    pub fn constructor_1(this: Ptr<Self>, mut a: f32, mut b: f32) {
        field!(this, x).write(a);
        field!(this, y).write(b);
    }
    pub fn operator_add(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Vec_>>) -> Vec_ {
        let this = this.const_cast();
        let o = o.const_cast();
        return {
            let __v: Value<Vec_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Vec_::constructor_1(
                __v.as_pointer(),
                ({ this.with(|__s| __s.x) } + { o.with(|__s| __s.x) }),
                ({ this.with(|__s| __s.y) } + { o.with(|__s| __s.y) }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(20)]
pub struct Box_ {
    #[offset(0)]
    #[byte_size(8)]
    pub lo: Vec_,
    #[offset(8)]
    #[byte_size(8)]
    pub hi: Vec_,
    #[offset(16)]
    pub n: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Option_ {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(32)]
    pub v: i32,
}
impl Option_ {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Option_>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, name).write(vec![0]);
        field!(this, v).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct String_ {
    #[offset(0)]
    #[byte_size(32)]
    s: Vec<i8>,
}
impl String_ {
    pub fn constructor_1(this: Ptr<Self>, mut c: Ptr<i8>) {
        field!(this, s).write({
            let mut __bytes = (c).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn c(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, s).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<String_>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Value_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Value__VTable>,
    #[offset(8)]
    pub v: i32,
}
pub struct Value__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Value_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Value_>),
    pub __destroy: fn(Ptr<Value_>),
    pub get: fn(LvalueRef<Value_>) -> i32,
}
impl Value_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Value_>(c"5Value"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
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
        get: |__this| Value_::get(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn get_virtual(this: LvalueRef<Value_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().get;
        __f(this)
    }
}
impl Polymorphic for Value_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Value_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Value_ {
    fn delete_virtual(__p: Ptr<Value_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Value_ {
    fn destroy_virtual(this: LvalueRef<Value_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Value_ {
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.v);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
        field!(this, v).write(0_i32);
    }
}
impl Destructible for Value_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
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
pub struct Rc_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Value_,
}
impl Rc_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Rc_>(c"2Rc"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Rc_>(offset_of_field!(Rc_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Rc_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Rc_>(offset_of_field!(Rc_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Rc_>(offset_of_field!(Rc_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            Rc_::get(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Rc_>(offset_of_field!(Rc_, __base)),
            ))
        },
    };
    pub fn get_virtual(this: LvalueRef<Rc_>) -> i32 {
        Value_::get_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Value_> for Rc_ {
    fn upcast(__p: Ptr<Rc_>) -> Ptr<Value_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Rc_> for Value_ {
    fn downcast(__p: Ptr<Value_>) -> Ptr<Rc_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Rc_>(offset_of_field!(Rc_, __base)))
    }
}
impl Polymorphic for Rc_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Rc_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Rc_ {
    fn delete_virtual(__p: Ptr<Rc_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Rc_ {
    fn destroy_virtual(this: LvalueRef<Rc_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Rc_ {
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 9;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Rc_>>) {
        let _a0 = _a0.const_cast();
        Value_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Rc_>) {
        let _a0 = _a0.as_pointer();
        Value_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Value_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Iterator_ {
    #[offset(0)]
    pub i: i32,
}
impl Iterator_ {
    pub fn next(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (field!(this, i).with_mut(|__v| __v.postfix_inc()) < 3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Constructor_ {
    #[offset(0)]
    pub k: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Result_ {
    #[offset(0)]
    pub ok: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Some_ {
    #[offset(0)]
    pub s: i32,
}
pub type Default_ = u32;
pub const Default__None: Default_ = 0;
pub const Default__Ok: Default_ = 1;
pub const Default__Err: Default_ = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Write_ {
    #[offset(0)]
    pub w: i32,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Clone_ {}
impl Clone_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Clone_>>) {
        let _a0 = _a0.const_cast();
        printf!(b"cc ");
    }
}
impl Default for Clone_ {
    fn default() -> Self {
        { Clone_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Drop_ {}
impl Destructible for Drop_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~Drop ");
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct UniquePtr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub t: Ptr<i32>,
}
impl UniquePtr_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut t: Ptr<i32>) {
        field!(this, t).write((t).clone());
    }
}
impl Destructible for UniquePtr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.t.clone()).delete();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<Vec_>), |v| CxxVector::construct((v), ()));
    {
        temporary!(__tmp_6: Value<Vec_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Vec_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut v),
            ({
                let __object = temporary!(
                    __tmp_6,
                    Vec_::constructor_1(__tmp_6.as_pointer(), 1_f32, 2_f32)
                );
                temporary!(
                    __tmp_7,
                    Vec_::constructor_1(__tmp_7.as_pointer(), 3_f32, 4_f32)
                );
                Vec_::operator_add(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            }),
        )
    };
    object!(b, (Box_), |b| {
        Vec_::constructor_1(field_ptr!(b.clone(), lo), 0_f32, 0_f32);
        Vec_::constructor_1(field_ptr!(b.clone(), hi), 1_f32, 1_f32);
        (field_ptr!(b.clone(), n)).write(3);
    });
    let o: Value<Option_> = Rc::new(RefCell::new(Option_ {
        name: {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"n")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        v: 4,
    }));
    let _dtor_o = DestroyGuard::new(&o);
    object!(
        s,
        String_::constructor_1(Ptr::<i8>::from_string_literal(b"str"))
    );
    let k: Value<i32> = Rc::new(RefCell::new(5));
    let mut p: Ptr_ = Ptr_ {
        p: (k.as_pointer()),
    };
    p.p.write(6);
    object!(r, (std_unique_ptr_Value__std_default_delete_Value__), |r| {
        temporary!(__tmp_8: Value<std_unique_ptr_Rc__std_default_delete_Rc__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_Value__std_default_delete_Value__::constructor_7_1(
            r.clone(),
            RvalueRef::bind(temporary!(
                __tmp_8,
                ({ make_unique_16(__tmp_8.as_pointer(),) })
            )),
        )
    });
    let it: Value<Iterator_> = Rc::new(RefCell::new(Iterator_ { i: 0 }));
    let mut c: i32 = 0;
    'loop_: while ({ Iterator_::next(LvalueRef::bind(it.as_pointer())) }) {
        c.postfix_inc();
    }
    let mut q: Constructor_ = Constructor_ { k: 1 };
    let mut res: Result_ = Result_ { ok: 2 };
    let mut so: Some_ = Some_ { s: 3 };
    let mut d: Default_ = Default__Err;
    let mut w: Write_ = Write_ { w: 4 };
    let c1: Value<Clone_> = Rc::new(RefCell::new(<Clone_>::default()));
    object!(c2, Clone_::constructor_2(LvalueRef::bind(c1.as_pointer())));
    let dd: Value<Drop_> = Rc::new(RefCell::new(<Drop_>::default()));
    let _dtor_dd = DestroyGuard::new(&dd);
    object!(u, UniquePtr_int_::constructor_1(Ptr::alloc(8)));
    object!(m, std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___::constructor_1());
    {
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assign!(*(( { temporary!(__tmp_9 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , ) } ) ).as_pointer()  = o )
    };
    {
        temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %g %d %s%d %s %d %d %d %d %d %d %d %d %d %d\n" , (v ).size() , ( (v ).element((0_usize )) .with(|__s| __s . y ) as f64 ) , { (*b.borrow()) . n  } , (field_ref!((( { temporary!(__tmp_10 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , ) } ) ).as_pointer() , name).decay() ) , { (*o.borrow()) . v  } , ( { String_::c ( LvalueRef::bind(s .as_pointer() ) , ) } ) , { (*k.borrow())  } , ( { Value_::get_virtual ( LvalueRef::bind(( { std_unique_ptr_Value__std_default_delete_Value__ :: operator_arrow ( LvalueRef::bind(r .as_pointer() ) , ) } ) ) , ) } ) , c , q . k , res . ok , so . s , ( d as i32 ) , w . w , ( { (*u.borrow()) . t .clone() } .read() ) , ( Default__None as i32 ) )
    };
    0
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<Option_>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<Option_>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Option_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Option_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Option_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Vec_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_Rc__std_default_delete_Rc__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Rc__std_default_delete_Rc__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Value__std_default_delete_Value__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Value__std_default_delete_Value__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
