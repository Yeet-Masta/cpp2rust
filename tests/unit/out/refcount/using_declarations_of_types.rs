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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
) -> Ptr<
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___,
> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>,
) -> Ptr<
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___,
> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>,
) -> Ptr<
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___,
> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ >,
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
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>>,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long__ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long__ {
    pub fn key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ >::default() , } } } }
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
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___
{
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___
{
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___
{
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
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write((Rc::new(RefCell::new(0_i32)), Rc::new(RefCell::new(0_u64))));
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(80)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(48)]
    pub value: (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>),
}
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___
{
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_10 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_10 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_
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
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_16 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___struct_std_pair_int__unsigned_long___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_11 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_15 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___struct_std_pair_int__unsigned_long____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___struct_std_pair_int__unsigned_long____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___struct_std_pair_int__unsigned_long___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___std_pair_int__unsigned_long___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_pair_int__unsigned_long___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_ , }
impl std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<(Value<i32>, Value<u64>) > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( *( *temporary!(__tmp_4,   { std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____std___cpp2rust_key_of_map_std_basic_string_char___std_pair_int__unsigned_long____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long_____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct n_S {
    #[offset(0)]
    pub b: u8,
    #[offset(8)]
    pub size: usize,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: u64 = 3_u64;
    let mut m: usize = n as usize;
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec!['a' as i8; (m) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_s = DestroyGuard::new(&s);
    object!(mut v, CxxVector<u64>, |v| CxxVector::construct(v, (m, n)));
    object!(t, std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____::constructor_1());
    {
        temporary!(__tmp_7: Value<(Value<i32>, Value<u64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_7 = Rc::new(RefCell::new((Rc::new(RefCell::new( 1  )), Rc::new(RefCell::new(   m as u64    ))) ))),) { (__tmp_6,) => { MoveAssignable::move_assign(((  { temporary!(__tmp_8 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ :: operator_index_5 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , ) }   ).as_pointer() ).bind_lvalue(), ((__tmp_6 ).clone()).bind_rvalue()).as_pointer() } }
    };
    let mut q: n_S = n_S {
        b: 250_u8,
        size: 7_usize,
    };
    q.b = { ((q.b as i32) + 10) as u8 };
    let mut d: isize = (((v).element(2_usize)) - ((v).element(0_usize))) as i64 as isize;
    {
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%lu %zu %s %zu %zu %d %zu %td\n" , n , m ,  s .decay()   , (v ).size() ,  *( *(  { temporary!(__tmp_9 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_pair_int__unsigned_long___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____ :: operator_index_5 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , ) }   ).as_pointer().upgrade().deref()  ).1.borrow()  ,   q . b as i32   , q . size , d )
    };
    0
}
pub fn allocator_allocate_17(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_18(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: LvalueRef<Const<u64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: RvalueRef<u64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_21(_a0: LvalueRef<CxxAllocator<u64>>, mut object: Ptr<u64>) {
    let _a0 = _a0.as_pointer();
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<(Value<i32>, Value<u64>)>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_pair_int__unsigned_long____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
pub fn __cpp2rust_init_globals() {}
