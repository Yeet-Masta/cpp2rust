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
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__ {
    #[offset(0)]
    #[byte_size(4)]
    pub allocator: A_std___cpp2rust_list_node_int__,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_list_node_int_>,
}
impl std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__ {
    pub fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<A_int_>>) {
        let other = other.const_cast();
        A_std___cpp2rust_list_node_int__::constructor_2_1(
            field_ptr!(this, allocator),
            LvalueRef::bind((other).clone()),
        );
        field!(this, object).write(
            ({
                allocator_traits_allocate_0(LvalueRef::bind(field_ptr!(this, allocator)), 1_usize)
            }),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let mut released: Ptr<std___cpp2rust_list_node_int_> = this.with(|__s| __s.object.clone());
        field!(this, object).write(Ptr::<std___cpp2rust_list_node_int_>::null());
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.object.clone())).is_null()) {
            ({
                allocator_traits_deallocate_1(
                    LvalueRef::bind(field_ptr!(this, allocator)),
                    this.with(|__s| __s.object.clone()),
                    1_usize,
                )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(4)]
    pub allocator: A_std___cpp2rust_tree_node_std_pair_const_int__int___,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<A_std_pair_const_int__int__ >>, ) { let other = other.const_cast(); A_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_2_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(( { allocator_traits_allocate_2 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) } ) ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . object .clone()) ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_3 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<A_int_>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(
            allocation,
            std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__::constructor_1(
                LvalueRef::bind((allocator).clone())
            )
        );
        {
            ({
                allocator_traits_construct_5(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            });
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__::release(
                LvalueRef::bind(allocation.as_pointer()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            ({
                allocator_traits_construct_7(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            });
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            ({
                allocator_traits_construct_9(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            });
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            ({
                allocator_traits_construct_11(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            });
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<A_int_>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                A_std___cpp2rust_list_node_int__::constructor_2_1(LvalueRef::bind(
                    (allocator).clone()
                ))
            );
            ({
                allocator_traits_destroy_13(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_1(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                A_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_2_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            ({
                allocator_traits_destroy_15(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_3(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_copied_16(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> A_std_pair_const_int__int__ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<A_std_pair_const_int__int__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <A_std_pair_const_int__int__ as AllocatorTraits>::select_on_container_copy_construction(
                (__v.as_pointer()),
                ((allocator).clone()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<A_std_pair_const_int__int__>>,
    b: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_18(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<A_std_pair_const_int__int__>>,
    b: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_17(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_20(
    allocator: LvalueRef<A_std_pair_const_int__int__>,
    other: LvalueRef<A_std_pair_const_int__int__>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_21(
    allocator: LvalueRef<A_std_pair_const_int__int__>,
    other: LvalueRef<Const<A_std_pair_const_int__int__>>,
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
        return ({ (a.read()) } < { (b.read()) });
    }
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<A_std_pair_const_int__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<A_std_pair_const_int__int__>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< A_std_pair_const_int__int__ > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} this .with(|__s| __s . __allocator_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<A_std_pair_const_int__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >::default() , } } } }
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_23(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_23(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
}
pub fn operator_cmp_24(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_shl_25(
    out: LvalueRef<Stream>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    return LvalueRef::bind({
        let mut __tmp_0 = {
            {
                let mut __tmp_1 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __tmp_2 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __v = Vec::with_capacity((__tmp_2) + 1);
                (__tmp_1).with_slice((__tmp_2), |__s| __v.extend_from_slice(__s));
                __v.push(0);
                __v
            }
        };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_0))));
        (out).clone()
    });
}
libcc2rs::shared_static!(
    pub static npos_26: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_cmp_27(
    a: LvalueRef<Const<std_basic_string_char__std_char_traits_char___A_char__>>,
    b: LvalueRef<Const<std_basic_string_char__std_char_traits_char___A_char__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_24(
            ({
                std_basic_string_char__std_char_traits_char___A_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_char__std_char_traits_char___A_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub fn operator_shl_28(
    os: LvalueRef<Stream>,
    s: LvalueRef<Const<std_basic_string_char__std_char_traits_char___A_char__>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let s = s.const_cast();
    return LvalueRef ::bind ( (( { operator_shl_25 ( LvalueRef ::bind ( (os ).clone() ) , ( { std_basic_string_char__std_char_traits_char___A_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((s ).clone()) , ) } ) , ) } ) ).as_pointer() ) ;
}
pub type anon_29 = usize;
pub const anon_29___local: anon_29 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char__std_char_traits_char___A_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i8,
    #[offset(28)]
    #[byte_size(4)]
    allocator_: A_char_,
}
impl std_basic_string_char__std_char_traits_char___A_char__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<A_char_>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(allocator.read());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<A_char_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___A_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_char__std_char_traits_char___A_char__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                ({
                    std_basic_string_char__std_char_traits_char___A_char__::__length(
                        (chars).clone(),
                    )
                }),
            )
        });
    }
    pub fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_char__std_char_traits_char___A_char__::data_113(
                        LvalueRef::bind(this.clone()),
                    )
                }),
                this.with(|__s| __s.size_),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i8>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_29___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_29___local as usize)
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___A_char__> {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<i8> = ({
                std_basic_string_char__std_char_traits_char___A_char__::__grow(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
            ({
                std_basic_string_char__std_char_traits_char___A_char__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
            ({
                std_basic_string_char__std_char_traits_char___A_char__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            });
        } else {
            ({
                std_basic_string_char__std_char_traits_char___A_char__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char__std_char_traits_char___A_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_3: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_3 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_30(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_i8);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        {
            let mut allocated: Ptr<i8> = ({
                allocator_traits_allocate_31(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i <= n) {
                    'for_body: {
                        ({
                            allocator_traits_construct_32(
                                LvalueRef::bind(field_ptr!(this, allocator_)),
                                allocated.offset((i) as isize),
                            )
                        });
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            if !((allocated).is_null()) {
                ({
                    allocator_traits_deallocate_33(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        (allocated).clone(),
                        (n).wrapping_add(1_usize),
                    )
                });
            }
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_char__std_char_traits_char___A_char__::max_size(LvalueRef::bind(
                    this.clone(),
                ))
            }))
        {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul(
                ({
                    std_basic_string_char__std_char_traits_char___A_char__::capacity(
                        LvalueRef::bind(this.clone()),
                    )
                }),
            ))
            && (n > (anon_29___local as usize))
        {
            (2_usize).wrapping_mul(
                ({
                    std_basic_string_char__std_char_traits_char___A_char__::capacity(
                        LvalueRef::bind(this.clone()),
                    )
                }),
            )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char__std_char_traits_char___A_char__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        let mut grown: Ptr<i8> = ({
            std_basic_string_char__std_char_traits_char___A_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_char__std_char_traits_char___A_char__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i8> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
}
impl Destructible for std_basic_string_char__std_char_traits_char___A_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_basic_string_char__std_char_traits_char___A_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.capacity_),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_list_node_int_>) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    fn downcast(__p: Ptr<std___cpp2rust_list_link>) -> Ptr<std___cpp2rust_list_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__A_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(4)]
    allocator_: A_int_,
}
impl std_list_int__A_int__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<A_int_>>) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(allocator.read());
        ({ std_list_int__A_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn get_allocator(this: LvalueRef<Const<Self>>) -> A_int_ {
        let this = this.const_cast();
        return this.with(|__s| __s.allocator_);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_list_int__A_int__::__link(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.end_.clone()),
                ({
                    std_list_int__A_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            ({
                std_list_int__A_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            });
            link = (next).clone();
        }
        ({ std_list_int__A_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_12(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.end_.clone()), next).write(this.with(|__s| __s.end_.clone()));
        field!(this.with(|__s| __s.end_.clone()), previous)
            .write(this.with(|__s| __s.end_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_4(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_list_int__A_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_list_int__A_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.end_.clone()).delete();
    }
}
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
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_3(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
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
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_tree_next_34(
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
pub fn __cpp2rust_tree_previous_35(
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
pub fn __cpp2rust_tree_replace_36(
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
pub fn __cpp2rust_tree_rotate_left_37(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_36((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_38(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_36((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_39(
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
                ({ __cpp2rust_tree_rotate_left_37((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_38((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_38((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_37((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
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
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_34(this.with(|__s| __s.__link_.clone())) });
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
        let __rhs = ({ __cpp2rust_tree_next_34(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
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
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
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
pub fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(20)]
    #[byte_size(4)]
    allocator_: A_std_pair_const_int__int__,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); A_std_pair_const_int__int__::constructor_1(field_ptr!(this, allocator_), 0 ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(( { __cpp2rust_copied_16 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(other.with(|__s| __s . allocator_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_35 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_39 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_6, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__std_less_int___A_std_pair_const_int__int____value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__std_less_int___A_std_pair_const_int__int____value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___A_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___A_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_less_int___A_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_less_int___A_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ > ) -> Ptr< std_map_int__int__std_less_int___A_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_less_int___A_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_less_int___A_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_less_int___A_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(((*((*temporary!(__tmp_8, ( { std_map_int__int__std_less_int___A_std_pair_const_int__int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_int__int__std_less_int___A_std_pair_const_int__int___>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___A_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__int__std_less_int___A_std_pair_const_int__int___::__try_emplace_12_int(
                LvalueRef::bind(this.clone()),
                __return.clone(),
                RvalueRef::bind((key).clone()),
            )
        });
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_9: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_9 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
libcc2rs::shared_static!(
    pub static live_41: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static total_42: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A_int_ {
    #[offset(0)]
    pub id: i32,
}
impl A_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_inc();
        (*total_42.with(Value::clone).borrow_mut()).postfix_inc();
        return libcc2rs::c_malloc(
            ((n as u64).wrapping_mul((::std::mem::size_of::<i32>() as u64)) as usize),
        )
        .reinterpret_cast::<i32>();
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut _a1: usize) {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_dec();
        libcc2rs::c_free(((p).to_any()));
    }
}
pub fn operator_eq_18(
    a: LvalueRef<Const<A_std_pair_const_int__int__>>,
    b: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A_std_pair_const_int__int__ {
    #[offset(0)]
    pub id: i32,
}
impl A_std_pair_const_int__int__ {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_inc();
        (*total_42.with(Value::clone).borrow_mut()).postfix_inc();
        return libcc2rs::c_malloc(((n as u64).wrapping_mul((8usize as u64)) as usize))
            .reinterpret_cast::<(Value<i32>, Value<i32>)>();
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<(Value<i32>, Value<i32>)>, mut _a1: usize) {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_dec();
        libcc2rs::c_free(((p).to_any()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A_char_ {
    #[offset(0)]
    pub id: i32,
}
impl A_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_inc();
        (*total_42.with(Value::clone).borrow_mut()).postfix_inc();
        return libcc2rs::c_malloc(
            ((n as u64).wrapping_mul((::std::mem::size_of::<i8>() as u64)) as usize),
        )
        .reinterpret_cast::<i8>();
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i8>, mut _a1: usize) {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_dec();
        libcc2rs::c_free(((p).to_any()));
    }
}
impl A_std___cpp2rust_list_node_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, o: LvalueRef<Const<A_int_>>) {
        let o = o.const_cast();
        field!(this, id).write(o.with(|__s| __s.id));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A_std___cpp2rust_list_node_int__ {
    #[offset(0)]
    pub id: i32,
}
impl A_std___cpp2rust_list_node_int__ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_inc();
        (*total_42.with(Value::clone).borrow_mut()).postfix_inc();
        return libcc2rs::c_malloc(((n as u64).wrapping_mul((24usize as u64)) as usize))
            .reinterpret_cast::<std___cpp2rust_list_node_int_>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_list_node_int_>,
        mut _a1: usize,
    ) {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_dec();
        libcc2rs::c_free(((p).to_any()));
    }
}
impl A_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub fn constructor_2_1(this: Ptr<Self>, o: LvalueRef<Const<A_std_pair_const_int__int__>>) {
        let o = o.const_cast();
        field!(this, id).write(o.with(|__s| __s.id));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    #[offset(0)]
    pub id: i32,
}
impl A_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_inc();
        (*total_42.with(Value::clone).borrow_mut()).postfix_inc();
        return libcc2rs::c_malloc(((n as u64).wrapping_mul((40usize as u64)) as usize))
            .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
        mut _a1: usize,
    ) {
        let this = this.as_pointer();
        (*live_41.with(Value::clone).borrow_mut()).postfix_dec();
        libcc2rs::c_free(((p).to_any()));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(v, (CxxVector<i32, A_int_>), |v| {
            temporary!(__tmp_10: Value<A_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::construct(
                (v.clone()),
                (
                    (temporary!(__tmp_10, A_int_::constructor_1(__tmp_10.as_pointer(), 3)))
                        .bind_lvalue_const(),
                ),
            )
        });
        CxxVector::push_back(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
        );
        CxxVector::push_back(
            (v.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
        );
        {
            temporary!(__tmp_15: Value<A_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (
                    {
                        {
                            let mut __tmp_12 = { (((*v.borrow()).size()) as u64) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_12)));
                        };
                        {
                            let mut __tmp_13 = { live_41.with(|rc| *rc.borrow()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
                            libcc2rs::cout()
                        }
                    },
                    {
                        temporary!(
                            __tmp_15,
                            Constructor::construct(
                                (__tmp_15.as_pointer()),
                                ((*v.borrow()).get_allocator(),)
                            )
                        )
                        .with(|__s| __s.id)
                    },
                ) {
                    (__tmp_11, mut __tmp_14) => {
                        __tmp_11.with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            }
        };
    }
    {
        object!(v, (std_list_int__A_int__), |v| {
            temporary!(__tmp_16: Value<A_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_list_int__A_int__::constructor_2(
                v.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_16,
                    A_int_::constructor_1(__tmp_16.as_pointer(), 3)
                )),
            )
        });
        {
            temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_17 = Rc::new(RefCell::new(1)));
                std_list_int__A_int__::push_back_45(
                    LvalueRef::bind(v.as_pointer()),
                    RvalueRef::bind(__tmp_17.as_pointer()),
                )
            })
        };
        {
            match (
                {
                    {
                        let mut __tmp_19 = {
                            (({ std_list_int__A_int__::size(LvalueRef::bind(v.as_pointer())) })
                                as u64)
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
                    };
                    {
                        let mut __tmp_20 = { (live_41.with(|rc| *rc.borrow()) > 0) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_20)));
                        libcc2rs::cout()
                    }
                },
                {
                    {
                        ({ std_list_int__A_int__::get_allocator(LvalueRef::bind(v.as_pointer())) })
                            .id
                    }
                },
            ) {
                (__tmp_18, mut __tmp_21) => {
                    __tmp_18.with_mut(|__v: &mut Stream| __v.put((__tmp_21)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        object!(
            v,
            std_map_int__int__std_less_int___A_std_pair_const_int__int___::constructor_1()
        );
        {
            temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_22 = Rc::new(RefCell::new(1)));
                std_map_int__int__std_less_int___A_std_pair_const_int__int___::operator_index_4(
                    LvalueRef::bind(v.as_pointer()),
                    RvalueRef::bind(__tmp_22.as_pointer()),
                )
            })
            .as_pointer()
            .write(2)
        };
        {
            {
                {
                    let mut __tmp_23 = {
                        (({
                            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(v .as_pointer() , __base) ) , )
                        }) as u64)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_23)));
                };
                {
                    let mut __tmp_24 = { (live_41.with(|rc| *rc.borrow()) > 0) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_24)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        object!(
            s,
            (std_basic_string_char__std_char_traits_char___A_char__),
            |s| {
                temporary!(__tmp_25: Value<A_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_basic_string_char__std_char_traits_char___A_char__::constructor_10(
                    s.clone(),
                    Ptr::<i8>::from_string_literal(b"a long string that is not in the buffer"),
                    LvalueRef::bind(temporary!(
                        __tmp_25,
                        A_char_::constructor_1(__tmp_25.as_pointer(), 0)
                    )),
                )
            }
        );
        match (
            match (
                ({
                    operator_shl_28(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(s.as_pointer()),
                    )
                })
                .as_pointer(),
                { (live_41.with(|rc| *rc.borrow()) > 0) },
            ) {
                (__tmp_27, mut __tmp_28) => {
                    __tmp_27.with_mut(|__v: &mut Stream| __v.put((__tmp_28)));
                    (__tmp_27).clone()
                }
            },
        ) {
            (__tmp_26,) => {
                __tmp_26.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        {
            {
                let mut __tmp_29 = { live_41.with(|rc| *rc.borrow()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_29)));
            };
            {
                let mut __tmp_30 = { (total_42.with(|rc| *rc.borrow()) > 0) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_30)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn allocator_traits_allocate_0(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut size: usize,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.as_pointer();
    return ({
        A_std___cpp2rust_list_node_int__::allocate(LvalueRef::bind((allocator).clone()), size)
    });
}
pub fn allocator_traits_allocate_2(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.as_pointer();
    return ({
        A_std___cpp2rust_tree_node_std_pair_const_int__int___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_allocate_31(allocator: LvalueRef<A_char_>, mut size: usize) -> Ptr<i8> {
    let allocator = allocator.as_pointer();
    return ({ A_char_::allocate(LvalueRef::bind((allocator).clone()), size) });
}
pub fn allocator_traits_deallocate_1(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut pointer: Ptr<std___cpp2rust_list_node_int_>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        A_std___cpp2rust_list_node_int__::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_3(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut pointer: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        A_std___cpp2rust_tree_node_std_pair_const_int__int___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_33(
    allocator: LvalueRef<A_char_>,
    mut pointer: Ptr<i8>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        A_char_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn __allocator_construct_43(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
    args: RvalueRef<i32>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_list_node_int_>();
        std___cpp2rust_list_node_int_::constructor_1_1(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn __allocator_construct_44(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    args_3: RvalueRef<std___cpp2rust_mapped>,
    args_4: RvalueRef<i32>,
) {
    let _a1 = _a1.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
        std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(
            __p.clone(),
            { (*args_3.upgrade().deref()) },
            RvalueRef::bind((args_4).clone()),
        );
        __p
    };
}
pub fn __allocator_construct_45(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
        std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn __allocator_construct_46(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
        std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn __allocator_construct_47(mut _a0: i64, _a1: LvalueRef<A_char_>, mut object: Ptr<i8>) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(0_i8);
        __p
    };
}
pub fn allocator_traits_construct_5(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
    args: RvalueRef<i32>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    ({
        __allocator_construct_43(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn allocator_traits_construct_7(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    args_2: RvalueRef<std___cpp2rust_mapped>,
    args_3: RvalueRef<i32>,
) {
    let allocator = allocator.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    ({
        __allocator_construct_44(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            RvalueRef::bind((args_2).clone()),
            RvalueRef::bind((args_3).clone()),
        )
    });
}
pub fn allocator_traits_construct_9(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    ({
        __allocator_construct_45(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn allocator_traits_construct_11(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    ({
        __allocator_construct_46(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn allocator_traits_construct_32(allocator: LvalueRef<A_char_>, mut object: Ptr<i8>) {
    let allocator = allocator.as_pointer();
    ({
        __allocator_construct_47(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    });
}
pub fn __allocator_destroy_48(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let _a1 = _a1.as_pointer();
}
pub fn __allocator_destroy_49(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let _a1 = _a1.as_pointer();
}
pub fn allocator_traits_destroy_13(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.as_pointer();
    ({
        __allocator_destroy_48(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    });
}
pub fn allocator_traits_destroy_15(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.as_pointer();
    ({
        __allocator_destroy_49(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    });
}
pub fn char_traits_eq_30(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_lt_23(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (((a.read()) as u8) as i32) } < { (((b.read()) as u8) as i32) });
    }
    panic!("ub: non-void function does not return a value")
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
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Cpp17AllocatorDestroy<i32> for A_int_ {}
impl Cpp17Allocator for A_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for A_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for A_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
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
impl Constructor<(RvalueRef<Self>,)> for A_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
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
impl Cpp17Allocator for A_std_pair_const_int__int__ {
    type ValueType = (Value<i32>, Value<i32>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<(Value<i32>, Value<i32>)> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<(Value<i32>, Value<i32>)>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for A_std_pair_const_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for A_std_pair_const_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_basic_string_char__std_char_traits_char___A_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___A_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__std_char_traits_char___A_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___A_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_int__A_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__A_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__A_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__A_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = npos_26.with(|_| ());
    let _ = live_41.with(|_| ());
    let _ = total_42.with(|_| ());
}
