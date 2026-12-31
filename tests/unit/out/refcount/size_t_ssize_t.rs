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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false__ { type DifferenceType = isize ; type ValueType = (Value<u64>, Value<u64>) ; type Pointer = Ptr< (Value<u64>, Value<u64>) > ; type Reference = LvalueRef<(Value<u64>, Value<u64>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true__ { type DifferenceType = isize ; type ValueType = (Value<u64>, Value<u64>) ; type Pointer = Ptr< (Value<u64>, Value<u64>) > ; type Reference = LvalueRef<Const<(Value<u64>, Value<u64>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct msghdr {
    #[offset(0)]
    #[byte_size(8)]
    pub msg_name: AnyPtr,
    #[offset(8)]
    pub msg_namelen: libc::socklen_t,
    #[offset(16)]
    #[byte_size(8)]
    pub msg_iov: Ptr<libcc2rs::Iovec>,
    #[offset(24)]
    pub msg_iovlen: usize,
    #[offset(32)]
    #[byte_size(8)]
    pub msg_control: AnyPtr,
    #[offset(40)]
    pub msg_controllen: usize,
    #[offset(48)]
    pub msg_flags: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cmsghdr {
    #[offset(0)]
    pub cmsg_len: usize,
    #[offset(8)]
    pub cmsg_level: i32,
    #[offset(12)]
    pub cmsg_type: i32,
    #[offset(16)]
    #[byte_size(0)]
    #[array_len(0)]
    pub __cmsg_data: Box<[u8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct mmsghdr {
    #[offset(0)]
    #[byte_size(56)]
    pub msg_hdr: msghdr,
    #[offset(56)]
    pub msg_len: u32,
}
pub fn end_0(arr_: Ptr<u64>) -> Ptr<u64> {
    return arr_.offset((4_u64) as isize);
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
pub struct std_less_unsigned_long_ {}
impl std_less_unsigned_long_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<u64>>,
        b: LvalueRef<Const<u64>>,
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
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<u64>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_2_1(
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<u64>,
    args_3: LvalueRef<u64>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<u64>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_2_3(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    args: LvalueRef<Const<(Value<u64>, Value<u64>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_1_4(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    args: RvalueRef<(Value<u64>, Value<u64>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_1_5(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_7(
    __return: Ptr<CxxAllocator<(Value<u64>, Value<u64>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_8(
    a: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_9(
    a: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_10(
    allocator: LvalueRef<CxxAllocator<(Value<u64>, Value<u64>)>>,
    other: LvalueRef<CxxAllocator<(Value<u64>, Value<u64>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_11(
    allocator: LvalueRef<CxxAllocator<(Value<u64>, Value<u64>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<u64>, Value<u64>)>>>,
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
pub struct std___cpp2rust_key_of_map_unsigned_long__unsigned_long_ {}
impl std___cpp2rust_key_of_map_unsigned_long__unsigned_long_ {
    pub fn key(value: LvalueRef<Const<(Value<u64>, Value<u64>)>>) -> LvalueRef<Const<u64>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<u64>, Value<u64>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<u64>, Value<u64>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<u64>, Value<u64>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_6 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<u64>, Value<u64>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { position : <std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: LvalueRef<Const<(Value<u64>, Value<u64>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub fn constructor_1_5(this: Ptr<Self>, args: RvalueRef<(Value<u64>, Value<u64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<u64>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_u64);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<u64>,
        args: LvalueRef<u64>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<u64>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_u64);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<u64>, Value<u64>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base)))
    }
}
pub fn __cpp2rust_tree_next_12(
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
pub fn __cpp2rust_tree_previous_13(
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
pub fn __cpp2rust_tree_replace_14(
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
pub fn __cpp2rust_tree_rotate_left_15(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_14((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_16(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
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
                ({ __cpp2rust_tree_rotate_left_15((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_16((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_16((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_15((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<u64>, Value<u64>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<u64>, Value<u64>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_12(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_12(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<u64>, Value<u64>);
    type Pointer = Ptr<(Value<u64>, Value<u64>)>;
    type Reference = LvalueRef<(Value<u64>, Value<u64>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<u64>, Value<u64>);
    type Pointer = Ptr<(Value<u64>, Value<u64>)>;
    type Reference = LvalueRef<Const<(Value<u64>, Value<u64>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_18(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>,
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
pub struct std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_unsigned_long_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<u64>, Value<u64>)>,
}
impl std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_unsigned_long_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_7 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<u64 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__find_81_unsigned_long ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<u64 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__lower_bound_79_unsigned_long ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_18 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std_pair_const_unsigned_long__unsigned_long_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<u64 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<u64 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_13 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_17 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_const_struct_std_pair_const_unsigned_long__unsigned_long__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_unsigned_long ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<u64 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_unsigned_long_ref_unsigned_long_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<u64 >, args_2: LvalueRef<u64 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_unsigned_long_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<u64 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_unsigned_long__unsigned_long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<u64>, Value<u64>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_unsigned_long__unsigned_long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<u64>, Value<u64>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_unsigned_long ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<u64 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_unsigned_long ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<u64 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__lower_bound_79_unsigned_long ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >, ) -> LvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_unsigned_long__unsigned_long__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_unsigned_long_,
}
impl std_map_unsigned_long__unsigned_long__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ , }
impl Upcast<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_> for std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ {  fn upcast(__p: Ptr< std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ > ) -> Ptr< std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___> for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ > ) -> Ptr< std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___>(offset_of_field!(std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___, __base))) } }
impl std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<u64 >>, ) -> LvalueRef<u64 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<u64 >, ) -> LvalueRef<u64 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(((*((*temporary!(__tmp_6, ( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn emplace_7_unsigned_long_ref_unsigned_long_ref_0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > , key: LvalueRef<u64 >, value: LvalueRef<u64 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); ( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::__try_emplace_12_unsigned_long_ref_unsigned_long_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , ) } ) ;
return ;
;
} pub fn try_emplace_8 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > , key: LvalueRef<Const<u64 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); ( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::__try_emplace_12_const_unsigned_long_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > , key: RvalueRef<u64 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::__try_emplace_12_unsigned_long ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_unsigned_long ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > , key: RvalueRef<u64 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_7: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_7 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std___cpp2rust_mapped_unsigned_long ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} fn __try_emplace_12_unsigned_long_ref_unsigned_long_ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > , key: LvalueRef<u64 >, args: LvalueRef<u64 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_8: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_8 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std___cpp2rust_mapped_unsigned_long_ref_unsigned_long_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} fn __try_emplace_12_const_unsigned_long_ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>, Value<bool>) > , key: LvalueRef<Const<u64 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_9: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_9 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std___cpp2rust_mapped_const_unsigned_long_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_unsigned_longarrarr_ {}
impl std_default_delete_unsigned_longarrarr_ {
    pub fn operator_call_3_unsigned_long(this: LvalueRef<Const<Self>>, mut p: Ptr<u64>) {
        let this = this.const_cast();
        const _: () = assert!((::std::mem::size_of::<u64>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_unsigned_long_ {}
impl std_default_delete_unsigned_long_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<u64>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<u64>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<u64>,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<u64>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_unsigned_longarrarr_> = Rc::new(RefCell::new(
            <std_default_delete_unsigned_longarrarr_>::default(),
        ));
        std_default_delete_unsigned_longarrarr_::operator_call_3_unsigned_long(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<u64>,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_unsigned_long_> =
            Rc::new(RefCell::new(<std_default_delete_unsigned_long_>::default()));
        std_default_delete_unsigned_long_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let mut old: Ptr<u64> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , )
            });
        }
    }
}
impl Default for std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
                pointer_: Ptr::<u64>::null(),
            }
        }
    }
}
impl std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<u64>) {
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_,
}
impl std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<u64> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
}
impl Destructible for std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<u64>::null());
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_).write(<std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ >::default() );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<u64> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , )
        });
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<u64>::null());
    }
}
pub fn make_unique_19(
    __return: Ptr<std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_u64).collect::<Box<[u64]>>()),
    );
    return;
}
pub fn add_sizes_20(mut a: usize, mut b: usize) -> usize {
    return (a).wrapping_add(b);
}
pub fn take_ulong_21(mut x: u64) -> u64 {
    return x;
}
pub fn sub_signed_22(mut a: isize, mut b: isize) -> isize {
    return (a - b);
}
pub fn size_t_in_rules_23() {
    let s: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_usize, 2_usize])));
    swap(
        ((s.decay().offset(0)).reinterpret_cast::<u64>()).bind_lvalue(),
        ((s.decay().offset(1)).reinterpret_cast::<u64>()).bind_lvalue(),
    );
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    swap((&mut a), (&mut b));
    assert!(({ ((*s.borrow())[(0) as usize] == 2_usize) && (a == 2_usize) }));
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let dst: Value<Box<[usize]>> = Rc::new(RefCell::new(
        (0..3).map(|_| 0_usize).collect::<Box<[usize]>>(),
    ));
    ({
        copy_24(
            src.decay(),
            src.decay().offset((3) as isize),
            (dst.decay()).reinterpret_cast::<u64>(),
        )
    });
    assert!(({ ((*dst.borrow())[(2) as usize] == 3_usize) }));
    let ar: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[u64]>::from(([1_u64, 2_u64, 3_u64]))));
    object!(ar2, (Box<[u64]>), |ar2| {
        (ar2.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<u64> = (ar2.clone()).decay();
        for __i in 0..3 {
            Constructor::construct(
                __p.offset(__i),
                ((ar.decay()).offset(__i).bind_lvalue_const(),),
            );
        }
    });
    {
        for __i in 0..3 {
            assign!(*(ar2.as_pointer()).decay().offset(__i) = *(ar.decay()).offset(__i));
        }
        (ar2.as_pointer())
    };
    object!(ar3, (Box<[u64]>), |ar3| {
        (ar3.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<u64> = (ar3.clone()).decay();
        for __i in 0..3 {
            Constructor::construct(__p.offset(__i), ((ar2.decay()).offset(__i).bind_rvalue(),));
        }
    });
    {
        for __i in 0..3 {
            assign!(*(ar3.as_pointer()).decay().offset(__i) = RvalueRef(*(ar.decay()).offset(__i)));
        }
        (ar3.as_pointer())
    };
    assert!(((ar3.decay().offset((1) as isize).read()) == 2_u64));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!((mx > mn));
    object!(m, std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_1());
    {
        temporary!(__tmp_10: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_10 = Rc::new(RefCell::new(1_u64 ))); std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , ) } ) ).as_pointer() .write( 2_u64 )
    };
    let key: Value<usize> = Rc::new(RefCell::new(3_usize));
    (( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( (key .as_pointer() ).reinterpret_cast::<u64 >() ) , ) } ) ).as_pointer() .write( 4_u64 ) ;
    {
        temporary!(__tmp_12: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_12 = Rc::new(RefCell::new(1_u64)));
                            std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::find_54 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , )
                        })
                    ))
                );
                temporary!(
                    __tmp_13 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_ne_18(
                    LvalueRef::bind(__tmp_11.as_pointer()),
                    LvalueRef::bind(__tmp_13.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) == 1_u64 ) ))
    };
    object!(m2, std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_4(RvalueRef::bind(m .as_pointer() )));
    assert!(
        (({
            std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::size ( LvalueRef::bind(field_ptr!(m2 .as_pointer() , __base) ) , )
        }) == 2_usize)
    );
    let p: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as u64))),
        Rc::new(RefCell::new((2 as u64))),
    )));
    assert!(((({ (*p.borrow()).get_value::<0>().as_pointer() }).read()) == 1_u64));
    object!(p2, ((Value<u64>, Value<u64>)), |p2| Constructor::construct(
        (p2.clone()),
        (((Rc::new(RefCell::new((
            Rc::new(RefCell::new((3))),
            Rc::new(RefCell::new((4)))
        ))))
        .as_pointer())
        .bind_rvalue(),)
    ));
    let pi: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((5))),
        Rc::new(RefCell::new((6))),
    )));
    object!(p3, ((Value<u64>, Value<u64>)), |p3| Constructor::construct(
        (p3.clone()),
        ((pi.as_pointer()).bind_lvalue_const(),)
    ));
    AssignableFrom::assign_from(
        (p.as_pointer()).bind_lvalue(),
        (pi.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    AssignableFrom::assign_from(
        (p.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new((
            Rc::new(RefCell::new((7))),
            Rc::new(RefCell::new((8))),
        ))))
        .as_pointer())
        .bind_rvalue(),
    )
    .as_pointer();
    assert!(
        ({
            ((*(*p.borrow()).0.borrow()) == 7_u64)
                && ((*(*p2.borrow()).1.borrow()) == 4_u64)
                && ((*(*p3.borrow()).0.borrow()) == 5_u64)
        })
    );
    object!(
        ua,
        (std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__),
        |ua| ({ make_unique_19(ua.clone(), 3_usize,) })
    );
    (( { std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(ua .as_pointer() ) , 1_usize , ) } ) ).as_pointer() .write( 4_u64 ) ;
    assert!((( ((( { std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(ua .as_pointer() ) , 1_usize , ) } ) ).as_pointer().read()) == 4_u64 ) ));
    object!(
        u,
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_1_1()
    );
    ({
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
            LvalueRef::bind(u.as_pointer()),
            Ptr::alloc((3_usize as u64)),
        )
    });
    let mut up: Ptr<usize> = ({
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::get(LvalueRef::bind(
            u.as_pointer(),
        ))
    })
    .reinterpret_cast::<usize>();
    assert!(
        (((up.read()) == 3_usize)
            && ((({
                std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
                    LvalueRef::bind(u.as_pointer()),
                )
            })
            .as_pointer()
            .read())
                == 3_u64))
    );
    object!(v, (CxxVector<u64>), |v| CxxVector::construct(
        (v.clone()),
        ((3_usize),)
    ));
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (5_usize));
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_15,
                Constructor::construct(
                    (__tmp_15.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    object!(mut v2, (CxxVector<u64>), |v2| CxxVector::construct_range(
        (v2),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(({ ((*v.borrow()).size() == 4_usize) && (((v2).element((1_usize)).read()) == 2_u64) }));
    let k: Value<usize> = Rc::new(RefCell::new(9_usize));
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), ({ ((*k.borrow()) as u64) }));
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), { ((*k.borrow()) as u64) });
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(__tmp_16 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_17 = Rc::new(RefCell::new((*v.borrow()).end()))))
                .bind_parameter_object();
            let __value = <u64>::reference_from(({ ((*k.borrow()) as u64) }));
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <u64 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                );
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
        }
    };
    swap(
        ({ (*v.borrow()).element((0_usize)) }).bind_lvalue(),
        ((k.as_pointer()).reinterpret_cast::<u64>()).bind_lvalue(),
    );
    let mut big: usize = ((libcc2rs::max(
        (({ (*v.borrow()).element((1_usize)) }).read()),
        ({ ((*k.borrow()) as u64) }),
    )) as usize);
    let elem: Ptr<usize> = ({ (*v.borrow()).element((2_usize)) }).reinterpret_cast::<usize>();
    elem.write({ (*k.borrow()) });
    let __rhs = ((({ (*v.borrow()).back() }).read()) as usize);
    (*k.borrow_mut()) = __rhs;
    {
        let __v: Value<(
            Value<
                std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_,
            >,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::emplace_7_unsigned_long_ref_unsigned_long_ref_0 ( LvalueRef::bind(m2 .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( (k .as_pointer() ).reinterpret_cast::<u64 >() ) , LvalueRef ::bind ( (k .as_pointer() ).reinterpret_cast::<u64 >() ) , )
        });
    };
    {
        temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(( { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::find_54 ( LvalueRef::bind(field_ptr!(m2 .as_pointer() , __base) ) , LvalueRef ::bind ( (k .as_pointer() ).reinterpret_cast::<u64 >() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow()) ) as usize ) == (*k.borrow()) ) ))
    };
    (( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_3 ( LvalueRef::bind(m2 .as_pointer() ) , LvalueRef ::bind ( (k .as_pointer() ).reinterpret_cast::<u64 >() ) , ) } ) ).as_pointer() .write( ( big as u64 ) ) ;
    let mv : Ptr< usize > = ((( { std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_3 ( LvalueRef::bind(m2 .as_pointer() ) , LvalueRef ::bind ( (k .as_pointer() ).reinterpret_cast::<u64 >() ) , ) } ) ).as_pointer() ).reinterpret_cast::<usize >() ;
    mv.write(1_usize);
    (*ar3.borrow_mut())[0_usize] = { ((*k.borrow()) as u64) };
    (*k.borrow_mut()) = ({ (*ar3.borrow())[1_usize] } as usize);
    let pk: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
        Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
    )));
    (*(*pk.borrow()).0.borrow_mut()) = ((*k.borrow()) as u64);
    let __rhs = ((*k.borrow()) as u64);
    ({
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
            LvalueRef::bind(u.as_pointer()),
        )
    })
    .as_pointer()
    .write(__rhs);
    let __rhs = ((*k.borrow()) as u64);
    (( { std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(ua .as_pointer() ) , 0_usize , ) } ) ).as_pointer() .write( __rhs ) ;
    object!(v3, (CxxVector<u64>), |v3| CxxVector::construct(
        (v3.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                ((*k.borrow()) as u64),
                ((*k.borrow()) as u64),
            ]))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_19: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v3.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_19,
                Constructor::construct(
                    (__tmp_19.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v3.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ({ ((*k.borrow()) as u64) }),
        )
    };
    CxxVector::resize_value(
        (v3.as_pointer()).bind_lvalue(),
        (5_usize),
        ({ ((*k.borrow()) as u64) }),
    );
    {
        temporary!(__tmp_21: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_20, {
                    let __it =
                        (temporary!(__tmp_21 = Rc::new(RefCell::new((*v3.borrow()).begin()))))
                            .bind_parameter_object();
                    let __last =
                        (temporary!(__tmp_22 = Rc::new(RefCell::new((*v3.borrow()).end()))))
                            .bind_parameter_object();
                    let __value = <u64>::reference_from(({ ((*k.borrow()) as u64) }));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_20.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (({ Rc::new(RefCell::new((*v3.borrow()).end())) }).as_pointer())
                    .bind_lvalue_const()
            ))
        )
    };
    assert!(
        ({
            ((*v3.borrow()).size() == 5_usize)
                && (big >= (*k.borrow()))
                && (((*(*pk.borrow()).1.borrow()) as usize) == (*k.borrow()))
        })
    );
    object!(
        ci,
        (RandomAccessIterator<u64>),
        |ci| Constructor::construct(
            (ci.clone()),
            (
                (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                    .bind_lvalue_const(),
            )
        )
    );
    assert!(
        (((Indirection::indirection((ci.as_pointer()).bind_lvalue_const()))
            .const_cast()
            .read())
            == 9_u64)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: usize = (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize);
    assert!((n == (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize)));
    let mut ul: u64 = 10_u64;
    let mut sz: usize = 20_usize;
    let mut mixed: usize = ((sz as u64).wrapping_add(ul) as usize);
    assert!((mixed == 30_usize));
    assert!((sz > (ul as usize)));
    assert!(((ul as usize) < sz));
    assert!((!(sz == (ul as usize))));
    let mut chain: usize = ((((sz as u64).wrapping_add(ul)).wrapping_add(5_u64))
        .wrapping_add((::std::mem::size_of::<i64>() as u64)) as usize);
    assert!(
        (chain == (((20 + 10) + 5) as usize).wrapping_add((::std::mem::size_of::<i64>() as usize)))
    );
    let mut acc: usize = 100_usize;
    acc = { ((acc as u64).wrapping_add((::std::mem::size_of::<f64>() as u64))) as usize };
    acc = { (acc).wrapping_mul(2_usize) };
    acc = { ((acc as u64).wrapping_sub(ul)) as usize };
    assert!(
        (acc == ((((100_usize).wrapping_add((::std::mem::size_of::<f64>() as usize))) as usize)
            .wrapping_mul(2_usize) as usize)
            .wrapping_sub(10_usize))
    );
    sz = (sz).wrapping_add(1_usize);
    assert!((sz == 21_usize));
    let mut fr: usize = ({
        add_sizes_20(
            ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)) as usize),
            (ul as usize),
        )
    });
    assert!(
        (fr == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
            .wrapping_add(10_usize))
    );
    let mut fr2: u64 = ({ take_ulong_21((sz as u64)) });
    assert!((fr2 == 21_u64));
    let mut lo: usize = ((libcc2rs::min(
        (sz as u64),
        ((::std::mem::size_of::<i64>() as u64).wrapping_add(ul)),
    )) as usize);
    let mut hi: usize = ((libcc2rs::max(
        ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64))),
        (ul),
    )) as usize);
    assert!((lo == (::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize)));
    assert!((hi == (::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize)));
    let mut bound: usize = ((libcc2rs::min((sz as u64), (4_usize as u64))) as usize);
    assert!((bound == 4_usize));
    let mut data: [i32; 8] = [0_i32; 8];
    let mut count: usize = (::std::mem::size_of::<[i32; 8]>() as usize)
        .wrapping_div((::std::mem::size_of::<i32>() as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < count) {
            'for_body: {
                data[(i) as usize] = (((i).wrapping_mul(2_usize)) as i32);
            }
            i.postfix_inc();
        }
    }
    let mut total: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < count) {
            'for_body: {
                total = { (total).wrapping_add((data[(i) as usize] as usize)) };
            }
            i.postfix_inc();
        }
    }
    assert!((total == 56_usize));
    let mut cond: usize = (if (sz > (ul as usize)) {
        (sz as u64).wrapping_add((::std::mem::size_of::<i32>() as u64))
    } else {
        ul
    } as usize);
    assert!((cond == (21_usize).wrapping_add((::std::mem::size_of::<i32>() as usize))));
    let mut arr: [usize; 4] = [0_usize, 1_usize, 2_usize, 3_usize];
    let mut idx: usize = (if (::std::mem::size_of::<i32>() > 2_usize) {
        2
    } else {
        0
    } as usize);
    assert!((arr[(idx) as usize] == 2_usize));
    let mut s1: isize = 5_isize;
    let mut s2: isize = 12_isize;
    let mut sd: isize = ({ sub_signed_22(s1, s2) });
    assert!((sd == (-7_i32 as isize)));
    assert!((sd < 0_isize));
    let mut l: i64 = 3_i64;
    let mut sm: isize = (((s2 as i64) + l) as isize);
    assert!((sm == 15_isize));
    assert!((sm > (l as isize)));
    let mut smin: isize = ((libcc2rs::min((sd as i64), (sm as i64))) as isize);
    let mut smax: isize = ((libcc2rs::max((sd as i64), (sm as i64))) as isize);
    assert!((smin == (-7_i32 as isize)));
    assert!((smax == 15_isize));
    let mut delta: isize = ((sz as isize) - (ul as isize));
    assert!((delta == 11_isize));
    let mut a64: i64 = 100_i64;
    let mut b: isize = 30_isize;
    a64 -= (b as i64);
    assert!((a64 == 70_i64));
    a64 += (b as i64);
    assert!((a64 == 100_i64));
    let mut c: isize = (-20_i32 as isize);
    a64 -= (c as i64);
    assert!((a64 == 120_i64));
    assert!(((((n).wrapping_rem(7_usize)) as i32) == 1));
    let mut mx: usize = 5_usize;
    let mut mins: [usize; 4] = [
        0_usize,
        ((libcc2rs::min((1_u64), (mx as u64))) as usize),
        ((libcc2rs::min((mx as u64), ((mx).wrapping_sub(3_usize) as u64))) as usize),
        mx,
    ];
    assert!((mins[(1) as usize] == 1_usize));
    assert!((mins[(2) as usize] == 2_usize));
    let pr: Value<(Value<u64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((sz as u64))),
        Rc::new(RefCell::new((1))),
    )));
    assert!(({ ((*(*pr.borrow()).0.borrow()) == 21_u64) }));
    let sizes: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_usize, 2_usize, 3_usize, 4_usize,
    ])));
    let mut sizes_end: Ptr<usize> =
        ({ end_0((sizes.decay()).reinterpret_cast::<u64>()) }).reinterpret_cast::<usize>();
    assert!((((sizes_end).clone() - sizes.decay()) as i64 == 4_i64));
    assert!((((sizes_end.offset(-((1) as isize))).read()) == 4_usize));
    let set: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
    (set.as_pointer()).with_mut(|__s| __s.zero());
    (set.as_pointer()).with_mut(|__s| __s.set((3)));
    assert!(
        (if (set.as_pointer()).with(|__s| __s.isset((3))) {
            1
        } else {
            0
        } != 0)
    );
    libcc2rs::cpp2rust_errno().write(42);
    assert!(((libcc2rs::cpp2rust_errno().read()) == 42));
    assert!((u32::from_be((u32::to_be((7_u32)))) == 7_u32));
    ({ size_t_in_rules_23() });
    return 0;
}
pub fn copy_24(mut first: Ptr<i32>, mut last: Ptr<i32>, mut out: Ptr<u64>) -> Ptr<u64> {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            out.write(((first.read()) as u64));
            out.prefix_inc();
        }
        first.prefix_inc();
    }
    return out;
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    type IndirectionResult = LvalueRef<(Value<u64>, Value<u64>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<u64>, Value<u64>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(cmsghdr);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
