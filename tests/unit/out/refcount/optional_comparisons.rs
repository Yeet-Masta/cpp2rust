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
        return ({ operator_lt_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
pub fn __cpp2rust_new_node_2(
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
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>>,
    mut object: Ptr<
        std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
    >,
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
pub fn __cpp2rust_same_allocator_5(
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
pub fn __cpp2rust_takes_memory_6(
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
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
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
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_optional_int_>, Value<Vec<i8>>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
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
            (field_ptr!(this, value)),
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
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<std_optional_int_>, Value<Vec<i8>>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
        >,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
            >,
        >,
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
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
        >,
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
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , value) ) ;
    }    pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >{
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_{
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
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
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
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
pub fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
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
impl std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<std_optional_int_>, Value<Vec<i8>>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_optional_int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::insert_42_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_optional_int_ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__lower_bound_79_class_std_optional_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_75_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_optional_int_ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_14 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > , mut last : Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_optional_int_>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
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
impl Upcast<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_> for std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ {  fn upcast(__p: Ptr< std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ > ) -> Ptr< std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____> for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ > ) -> Ptr< std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____>(offset_of_field!(std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____, __base))) } }
impl std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<std_optional_int_>, Value<Vec<i8>>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
libcc2rs::shared_static!(
    pub static nullopt_16: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_Id_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<Id>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((*value.upgrade().deref())));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_Id_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Id>,
}
impl std_optional_Id_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_deref_25(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Id>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
}
impl Destructible for std_optional_Id_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
impl Default for std_optional_Id_ {
    fn default() -> Self {
        {
            std_optional_Id_ {
                value_: Ptr::<Id>::null(),
            }
        }
    }
}
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
}
impl std_optional_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        field!(this, value_).write(Ptr::<i32>::null());
    }
    pub fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std_optional_int_>>) {
        let other = other.const_cast();
        field!(this, value_).write(Ptr::<i32>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            field!(this, value_).write(Ptr::alloc((other.with(|__s| __s.value_.clone()).read())));
        }
    }
    pub fn constructor_5(this: Ptr<Self>, other: RvalueRef<std_optional_int_>) {
        let other = other.as_pointer();
        field!(this, value_).write(Ptr::<i32>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            field!(this, value_).write(Ptr::alloc((other.with(|__s| __s.value_.clone()).read())));
        }
    }
    pub fn operator_deref_25(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn value_or_35_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let other = other.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            return (this.with(|__s| __s.value_.clone()).read());
        }
        return ((other.read()) as i32);
    }
}
impl Destructible for std_optional_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Vec<i8>>,
}
impl std_optional_std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        field!(this, value_).write(Ptr::<Vec<i8>>::null());
    }
    pub fn operator_deref_25(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn operator_assign_18_const_char_ptr_0(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_const_char_ptr_>,
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if !({ std_optional_const_char_ptr_::has_value(LvalueRef::bind((other).clone())) }) {
            ({ std_optional_std_basic_string_char__::reset(LvalueRef::bind(this.clone())) });
        } else if !((this.with(|__s| __s.value_.clone())).is_null()) {
            {
                let mut __tmp_4 = {
                    (({
                        std_optional_const_char_ptr_::operator_deref_27(RvalueRef::bind(
                            (other).clone(),
                        ))
                    })
                    .as_pointer()
                    .read())
                };
                let __s = (__tmp_4).to_c_bytes();
                this.with(|__s| __s.value_.clone())
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            };
        } else {
            let __rhs = Ptr::alloc({
                let mut __bytes = (({
                    std_optional_const_char_ptr_::operator_deref_27(RvalueRef::bind(
                        (other).clone(),
                    ))
                })
                .as_pointer()
                .read())
                .to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            field!(this, value_).write(__rhs);
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_optional_std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default for std_optional_std_basic_string_char__ {
    fn default() -> Self {
        {
            std_optional_std_basic_string_char__ {
                value_: Ptr::<Vec<i8>>::null(),
            }
        }
    }
}
impl std_optional_const_char_ptr_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: Ptr<i8>) {
        field!(this, value_).write(Ptr::alloc(value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Ptr<i8>>,
}
impl std_optional_const_char_ptr_ {
    pub fn operator_deref_27(this: RvalueRef<Self>) -> RvalueRef<Ptr<i8>> {
        let this = this.as_pointer();
        return RvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
}
impl Destructible for std_optional_const_char_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
impl std_optional_Id_ {}
impl std_optional_int_ {}
impl std_optional_const_char_ptr_ {}
pub fn operator_eq_17(
    a: LvalueRef<Const<std_optional_Id_>>,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) }) as i32) } == {
        (({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) }) as i32)
    }) && ((!({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) }))
        || ({
            Id::operator_eq(
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_25(LvalueRef::bind((a).clone())) })
                        .const_cast(),
                ),
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_25(LvalueRef::bind((b).clone())) })
                        .const_cast(),
                ),
            )
        }));
}
pub fn operator_lt_18(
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
                        ({ std_optional_Id_::operator_deref_25(LvalueRef::bind((a).clone())) })
                            .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({ std_optional_Id_::operator_deref_25(LvalueRef::bind((b).clone())) })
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
                (({ std_optional_int_::operator_deref_25(LvalueRef::bind((a).clone())) })
                    .const_cast()
                    .read())
            } < {
                (({ std_optional_int_::operator_deref_25(LvalueRef::bind((b).clone())) })
                    .const_cast()
                    .read())
            }));
}
pub fn operator_eq_19(mut _a0: std_nullopt_t, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let b = b.const_cast();
    return !({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) });
}
pub fn operator_ne_20(mut _a0: std_nullopt_t, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let b = b.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) });
}
pub fn operator_lt_21(mut _a0: std_nullopt_t, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let b = b.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) });
}
pub fn operator_gt_22(a: LvalueRef<Const<std_optional_Id_>>, mut _a1: std_nullopt_t) -> bool {
    let a = a.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) });
}
pub fn operator_eq_23(a: LvalueRef<Const<std_optional_Id_>>, b: LvalueRef<Const<Id>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((a).clone())) })
        && ({
            Id::operator_eq(
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_25(LvalueRef::bind((a).clone())) })
                        .const_cast(),
                ),
                LvalueRef::bind((b).clone()),
            )
        });
}
pub fn operator_eq_24(a: LvalueRef<Const<Id>>, b: LvalueRef<Const<std_optional_Id_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_Id_::has_value(LvalueRef::bind((b).clone())) })
        && ({
            Id::operator_eq(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(
                    ({ std_optional_Id_::operator_deref_25(LvalueRef::bind((b).clone())) })
                        .const_cast(),
                ),
            )
        });
}
pub fn operator_ne_25(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return (!({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) }))
        || (match (({
            std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind((a).clone()))
        })
        .const_cast(),)
        {
            (__tmp_5,) => (b).with_c_str(|__s| {
                (*__tmp_5.upgrade().deref())[..(*__tmp_5.upgrade().deref()).len().saturating_sub(1)]
                    != *__s
            }),
        });
}
pub fn operator_gt_26(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return ({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) })
        && ({
            basic_string_operator_Greater_27(
                LvalueRef::bind(
                    ({
                        std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind(
                            (a).clone(),
                        ))
                    })
                    .const_cast(),
                ),
                (b).clone(),
            )
        });
}
pub fn operator_le_28(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (!({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) }))
        || ((*({
            std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind((a).clone()))
        })
        .const_cast()
        .upgrade()
        .deref())
        .compare_chars((*b.upgrade().deref()).chars())
        .is_le());
}
pub fn operator_ge_29(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return ({ std_optional_std_basic_string_char__::has_value(LvalueRef::bind((a).clone())) })
        && ({
            basic_string_operator_GreaterEqual_30(
                LvalueRef::bind(
                    ({
                        std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind(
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
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Id>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, (std_optional_Id_), |a| {
        temporary!(__tmp_6: Value<Id > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_Id_::constructor_6_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(Id { v: 1 })))),
        )
    });
    let b: Value<std_optional_Id_> = Rc::new(RefCell::new(<std_optional_Id_>::default()));
    let _dtor_b = DestroyGuard::new(&b);
    {
        temporary!(__tmp_15: Value<Id > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<Id > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                                                let mut __tmp_14 = {
                                                    ({
                                                        temporary!(
                                                            __tmp_15 =
                                                                Rc::new(RefCell::new(Id { v: 1 }))
                                                        );
                                                        operator_eq_23(
                                                            LvalueRef::bind(a.as_pointer()),
                                                            LvalueRef::bind(__tmp_15.as_pointer()),
                                                        )
                                                    })
                                                };
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.put((__tmp_14))
                                                });
                                                libcc2rs::cout()
                                            },
                                            {
                                                ({
                                                    temporary!(
                                                        __tmp_17 =
                                                            Rc::new(RefCell::new(Id { v: 2 }))
                                                    );
                                                    operator_eq_24(
                                                        LvalueRef::bind(__tmp_17.as_pointer()),
                                                        LvalueRef::bind(a.as_pointer()),
                                                    )
                                                })
                                            },
                                        ) {
                                            (__tmp_13, mut __tmp_16) => {
                                                __tmp_13.with_mut(|__v: &mut Stream| {
                                                    __v.put((__tmp_16))
                                                });
                                                (__tmp_13).clone()
                                            }
                                        },
                                        {
                                            ({
                                                operator_lt_18(
                                                    LvalueRef::bind(b.as_pointer()),
                                                    LvalueRef::bind(a.as_pointer()),
                                                )
                                            })
                                        },
                                    ) {
                                        (__tmp_12, mut __tmp_18) => {
                                            __tmp_12
                                                .with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
                                            (__tmp_12).clone()
                                        }
                                    },
                                    {
                                        ({
                                            operator_eq_17(
                                                LvalueRef::bind(a.as_pointer()),
                                                LvalueRef::bind(b.as_pointer()),
                                            )
                                        })
                                    },
                                ) {
                                    (__tmp_11, mut __tmp_19) => {
                                        __tmp_11.with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((true)));
                                    libcc2rs::cout()
                                }
                            },
                            {
                                ({
                                    operator_eq_19(
                                        nullopt_16.with(|rc| *rc.borrow()),
                                        LvalueRef::bind(b.as_pointer()),
                                    )
                                })
                            },
                        ) {
                            (__tmp_10, mut __tmp_20) => {
                                __tmp_10.with_mut(|__v: &mut Stream| __v.put((__tmp_20)));
                                (__tmp_10).clone()
                            }
                        },
                        {
                            ({
                                operator_ne_20(
                                    nullopt_16.with(|rc| *rc.borrow()),
                                    LvalueRef::bind(a.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_9, mut __tmp_21) => {
                            __tmp_9.with_mut(|__v: &mut Stream| __v.put((__tmp_21)));
                            (__tmp_9).clone()
                        }
                    },
                    {
                        ({
                            operator_lt_21(
                                nullopt_16.with(|rc| *rc.borrow()),
                                LvalueRef::bind(a.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_8, mut __tmp_22) => {
                        __tmp_8.with_mut(|__v: &mut Stream| __v.put((__tmp_22)));
                        (__tmp_8).clone()
                    }
                },
                {
                    ({
                        operator_gt_22(
                            LvalueRef::bind(a.as_pointer()),
                            nullopt_16.with(|rc| *rc.borrow()),
                        )
                    })
                },
            ) {
                (__tmp_7, mut __tmp_23) => {
                    __tmp_7.with_mut(|__v: &mut Stream| __v.put((__tmp_23)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(m, (std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ), |m| { temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_25: Value<Box<[ (Value<std_optional_int_>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_24: Value<CxxInitializerList<(Value<std_optional_int_>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_25, { ( { temporary!(__tmp_26 = Rc::new(RefCell::new(1 ))); pair_construct_31 ( __tmp_25.as_pointer().decay().offset(0) , RvalueRef ::bind ( __tmp_26.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"one" ) , ) } ) ;
( { pair_construct_32 ( __tmp_25.as_pointer().decay().offset(1) , LvalueRef ::bind ( nullopt_16.with(|v| v.as_pointer()) ) , Ptr::<i8 >::from_string_literal(b"none" ) , ) } ) ;
} ).decay() ), 2) )))) )  });
    {
        let __begin1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )) ;
        let __end1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while ({
            operator_ne_15(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_33 : Ptr< (Value<std_optional_int_>, Value<Vec<i8>>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                let k: Ptr<std_optional_int_> = ({
                    (*__decomp_33.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let v: Ptr<Vec<i8>> = ({
                    (*__decomp_33.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                {
                    temporary!(__tmp_28: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        {
                            let mut __tmp_27 = {
                                ({
                                    temporary!(__tmp_28 = Rc::new(RefCell::new(-1_i32)));
                                    std_optional_int_::value_or_35_int(
                                        LvalueRef::bind((k).clone()),
                                        RvalueRef::bind(__tmp_28.as_pointer()),
                                    )
                                })
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&(*v.upgrade().deref()))))
                            });
                        }
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    let s: Value<std_optional_std_basic_string_char__> = Rc::new(RefCell::new(
        <std_optional_std_basic_string_char__>::default(),
    ));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_31 = {
                            ({
                                operator_ge_29(
                                    LvalueRef::bind(s.as_pointer()),
                                    Ptr::<i8>::from_string_literal(b"a"),
                                )
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_31)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            operator_ne_25(
                                LvalueRef::bind(s.as_pointer()),
                                Ptr::<i8>::from_string_literal(b"a"),
                            )
                        })
                    },
                ) {
                    (__tmp_30, mut __tmp_32) => {
                        __tmp_30.with_mut(|__v: &mut Stream| __v.put((__tmp_32)));
                        (__tmp_30).clone()
                    }
                },
                {
                    ({
                        temporary!(
                            __tmp_34 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        operator_le_28(
                            LvalueRef::bind(s.as_pointer()),
                            LvalueRef::bind(__tmp_34.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_29, mut __tmp_33) => {
                    __tmp_29.with_mut(|__v: &mut Stream| __v.put((__tmp_33)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_35: Value<std_optional_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_35,
                std_optional_const_char_ptr_::constructor_6_1(
                    __tmp_35.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"conv")
                )
            );
            std_optional_std_basic_string_char__::operator_assign_18_const_char_ptr_0(
                LvalueRef::bind(s.as_pointer()),
                RvalueRef::bind(__tmp_35.as_pointer()),
            )
        })
    };
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        (&(*({
                            std_optional_std_basic_string_char__::operator_deref_26(
                                LvalueRef::bind(s.as_pointer()),
                            )
                        })
                        .as_pointer()
                        .upgrade()
                        .deref())),
                    ))
                });
                libcc2rs::cout()
            },
            {
                ({
                    operator_gt_26(
                        LvalueRef::bind(s.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"a"),
                    )
                })
            },
        ) {
            (__tmp_36, mut __tmp_37) => {
                __tmp_36.with_mut(|__v: &mut Stream| __v.put((__tmp_37)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn pair_construct_31(
    __return: Ptr<(Value<std_optional_int_>, Value<Vec<i8>>)>,
    first: RvalueRef<i32>,
    second: Ptr<i8>,
) {
    let first = first.as_pointer();
    {
        std_optional_int_::constructor_6_1(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write({
            let mut __bytes = (second).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    };
    return;
}
pub fn pair_construct_32(
    __return: Ptr<(Value<std_optional_int_>, Value<Vec<i8>>)>,
    first: LvalueRef<Const<std_nullopt_t>>,
    second: Ptr<i8>,
) {
    let first = first.const_cast();
    {
        std_optional_int_::constructor_2((__return.clone()).with(|__p| __p.0.as_pointer()), {
            (*first.upgrade().deref())
        });
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write({
            let mut __bytes = (second).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    };
    return;
}
pub fn basic_string_operator_Greater_27(a: LvalueRef<Const<Vec<i8>>>, mut b: Ptr<i8>) -> bool {
    let a = a.const_cast();
    return ((*a.upgrade().deref()).compare_chars(&(b).to_c_bytes()) as i32 > 0);
}
pub fn basic_string_operator_GreaterEqual_30(a: LvalueRef<Const<Vec<i8>>>, mut b: Ptr<i8>) -> bool {
    let a = a.const_cast();
    return ((*a.upgrade().deref()).compare_chars(&(b).to_c_bytes()) as i32 >= 0);
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_optional_int_>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_optional_int_::constructor_4(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_optional_int_::constructor_4(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_optional_int_::constructor_5(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_optional_Id_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_Id_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_Id_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_Id_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_const_char_ptr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_const_char_ptr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_const_char_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::move_assign is never defined")
    }
}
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
    let _ = nullopt_16.with(|_| ());
}
