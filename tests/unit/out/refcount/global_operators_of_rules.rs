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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_S__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_S__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_S__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_S__true__ {
    type DifferenceType = isize;
    type ValueType = S;
    type Pointer = Ptr<S>;
    type Reference = LvalueRef<Const<S>>;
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_int__int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
    args: LvalueRef<Const<S>>,
) -> Ptr<std___cpp2rust_tree_node_S_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_S_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_S_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
    args: RvalueRef<S>,
) -> Ptr<std___cpp2rust_tree_node_S_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_S_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_S_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_int__int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_2(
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
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
    mut object: Ptr<std___cpp2rust_tree_node_S_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_6(
    __return: Ptr<CxxAllocator<S>>,
    allocator: LvalueRef<Const<CxxAllocator<S>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_7(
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
pub fn __cpp2rust_same_allocator_8(
    a: LvalueRef<Const<CxxAllocator<S>>>,
    b: LvalueRef<Const<CxxAllocator<S>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_9(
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
pub fn __cpp2rust_takes_memory_10(
    a: LvalueRef<Const<CxxAllocator<S>>>,
    b: LvalueRef<Const<CxxAllocator<S>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_11(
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
pub fn __cpp2rust_move_allocator_12(
    allocator: LvalueRef<CxxAllocator<S>>,
    other: LvalueRef<CxxAllocator<S>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_14(
    allocator: LvalueRef<CxxAllocator<S>>,
    other: LvalueRef<Const<CxxAllocator<S>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_15(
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
pub struct std_less_std_pair_int__int__ {}
impl std_less_std_pair_int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
        b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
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
pub struct std_less_S_ {}
impl std_less_S_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<S>>,
        b: LvalueRef<Const<S>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_lt_16(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_pair_int__int__ {}
impl std___cpp2rust_key_of_set_std_pair_int__int__ {
    pub fn key(
        value: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_S_ {}
impl std___cpp2rust_key_of_set_S_ {
    pub fn key(value: LvalueRef<Const<S>>) -> LvalueRef<Const<S>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > = field!(this , __node_).cloned() ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_S_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<S>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_S_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<S>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_S_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<S>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__::constructor_3(RvalueRef::bind((other ).clone() )));
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__::swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(taken.as_pointer()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_5(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ {
                __node_: Ptr::<std___cpp2rust_tree_node_S_>::null(),
                __allocator_: Ptr::<CxxAllocator<S>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_S__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_S__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S___ { position : <std___cpp2rust_tree_iterator_S__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_S___S__std_allocator_S__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl std___cpp2rust_tree_node_S_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<S>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(*args.upgrade().deref());
    }
}
impl std___cpp2rust_tree_node_S_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<S>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(*args.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_S_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(4)]
    pub value: S,
}
pub fn __cpp2rust_tree_next_17(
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
pub fn __cpp2rust_tree_previous_18(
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
pub fn __cpp2rust_tree_replace_19(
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
pub fn __cpp2rust_tree_rotate_left_20(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_19((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_21(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_19((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_22(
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
                    __cpp2rust_tree_rotate_left_20((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_21((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_21((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_20((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_int__int__,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_int__int__,
                    __base
                ))
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int__int___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_int__int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_S__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_S__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<S>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_tree_node_S_>(offset_of_field!(
                    std___cpp2rust_tree_node_S_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<S> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_tree_node_S_>(offset_of_field!(
                    std___cpp2rust_tree_node_S_,
                    __base
                ))),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_S__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_S__true_ = (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_17(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_S__true_ {
    type DifferenceType = isize;
    type ValueType = S;
    type Pointer = Ptr<S>;
    type Reference = LvalueRef<Const<S>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_S__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_S__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_ne_23(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_S__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_S__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__int__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_pair_int__int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_7 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , value: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); let value = value.const_cast(); { return   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__insert_node ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__new_77_const_struct_std_pair_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_24 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__new_77_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<(Value<i32>, Value<i32>) >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
link = if   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} return parent ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_22 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); { return   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   , (node ).clone() , ) }   ;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this = this.as_pointer(); { let key : Ptr< (Value<i32>, Value<i32>) > = (  { std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ;
;
;
let mut next : Ptr< std___cpp2rust_tree_link > = (hint . __link_ ).clone() ;
;
;
if (  { (next ).clone() } != { field!(this , header_).cloned()  }  ) && (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( (next ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { next =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__lower_bound_81_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} else if (  { (next ).clone() } != { field!(field!(this , header_).cloned() , left).cloned()  }  ) && (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key (   { __cpp2rust_tree_previous_18 ( (next ).clone() , ) }   , ) }   ).const_cast() ) , ) }   ) { next =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__upper_bound_82_struct_std_pair_int__int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} let mut left : bool = if  { (next ).clone() } == { field!(this , header_).cloned()  }  {   field!(this , size_).read() == 0_usize   } else { ( field!(next , left).cloned() ).is_null() } ;
;
;
  { __cpp2rust_tree_insert_22 ( field!(this , header_).cloned() , if left { (next ).clone() } else {   { __cpp2rust_tree_previous_18 ( (next ).clone() , ) }   } , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__new_77_const_struct_std_pair_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_const_struct_std_pair_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __upper_bound_82_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if   { std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_S_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<S>,
}
impl std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ {
    pub fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<S>>) {
        let values = values.as_pointer();
        field!(this, header_).write(Ptr::alloc(<std___cpp2rust_tree_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, compare_).write(<std_less_S_>::default());
        field!(this, allocator_).write(CxxAllocator::zero_init());
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind(this.clone()) , )
        };
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::insert_43_const_struct_S_ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >>,
    ) {
        let other = other.const_cast();
        field!(this, header_).write(Ptr::alloc(<std___cpp2rust_tree_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, compare_).write(field!(other, compare_).read());
        {
            __cpp2rust_copied_6(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind(this.clone()) , )
        };
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
        };
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >,
    ) {
        let other = other.as_pointer();
        field!(this, header_).write(field!(other, header_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, compare_).write(field!(other, compare_).read());
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_tree_link>::default());
        field!(other, header_).write(__rhs);
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind((other ).clone()) , )
        };
    }
    pub fn begin_18(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_S__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_S__true_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, header_).cloned(), left).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_21(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_S__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_S__true_::constructor_2(
                __v.as_pointer(),
                field!(this, header_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , )
        };
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__reset ( LvalueRef::bind(this.clone()) , )
        };
    }
    pub fn insert_37(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<std___cpp2rust_tree_iterator_S__true_>, Value<bool>)>,
        value: LvalueRef<Const<S>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut parent: Ptr<std___cpp2rust_tree_link> = {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , )
            };
            if (parent).is_null() {
                __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
                return;
            }
            __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__new_77_const_struct_S_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn insert_40(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_S__true_,
        value: LvalueRef<Const<S>>,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            return {
                temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_S__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ( *( *temporary!(__tmp_1,   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn lower_bound_60(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<S>>,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_pointer();
        let key = key.const_cast();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_S__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_S__true_::constructor_2(__v.as_pointer(), {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__lower_bound_81_struct_S ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , )
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __delete(this: LvalueRef<Const<Self>>, mut node: Ptr<std___cpp2rust_tree_node_S_>) {
        let this = this.const_cast();
        {
            __cpp2rust_delete_5(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_8(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            swap(
                (field_ptr!(this, header_)).bind_lvalue(),
                (field_ptr!(other, header_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_tree_iterator_S__true_> = Rc::new(RefCell::new({
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::begin_18 ( LvalueRef::bind((other ).clone()) , )
            }));
            'loop_: while {
                temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_S__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new({
                            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::end_21 ( LvalueRef::bind((other ).clone()) , )
                        }))
                    );
                    operator_ne_23(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_2.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    {
                        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__new_77_struct_S ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_S__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , )
                    };
                }
                std___cpp2rust_tree_iterator_S__true_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::clear ( LvalueRef::bind((other ).clone()) , )
        });
    }
    fn __key(mut link: Ptr<std___cpp2rust_tree_link>) -> LvalueRef<Const<S>> {
        return LvalueRef::bind(
            ({
                std___cpp2rust_key_of_set_S_::key(LvalueRef::bind(field_ptr!(
                    (link).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_S_>(
                        offset_of_field!(std___cpp2rust_tree_node_S_, __base)
                    )),
                    value
                )))
            })
            .const_cast(),
        );
    }
    fn __unique_parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<S>>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.const_cast();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = field!(this, header_).cloned();
        let mut link: Ptr<std___cpp2rust_tree_link> =
            field!(field!(this, header_).cloned(), parent).cloned();
        let mut left: bool = true;
        'loop_: while !((link).is_null()) {
            parent = (link).clone();
            left = {
                std_less_S_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , )
            };
            link = if left {
                field!(link, left).cloned()
            } else {
                field!(link, right).cloned()
            };
        }
        let mut previous: Ptr<std___cpp2rust_tree_link> = (parent).clone();
        if left {
            if { (parent).clone() } == { field!(field!(this, header_).cloned(), left).cloned() } {
                return parent;
            }
            previous = { __cpp2rust_tree_previous_18((parent).clone()) };
        }
        return if {
            std_less_S_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , )
        } {
            parent
        } else {
            Ptr::<std___cpp2rust_tree_link>::null()
        };
    }
    fn __attach(
        this: LvalueRef<Self>,
        mut parent: Ptr<std___cpp2rust_tree_link>,
        mut node: Ptr<std___cpp2rust_tree_node_S_>,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_pointer();
        let mut left: bool = ({ (parent).clone() } == { field!(this, header_).cloned() })
            || ({
                std_less_S_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , )
            });
        {
            __cpp2rust_tree_insert_22(
                field!(this, header_).cloned(),
                (parent).clone(),
                left,
                (node).map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_tree_iterator_S__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_S__true_::constructor_2(
                __v.as_pointer(),
                (node).map_non_null(|__p| field_ptr!(__p, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __insert_node(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<std___cpp2rust_tree_iterator_S__true_>, Value<bool>)>,
        mut node: Ptr<std___cpp2rust_tree_node_S_>,
    ) {
        let this = this.as_pointer();
        {
            let mut parent: Ptr<std___cpp2rust_tree_link> = {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , )
            };
            if (parent).is_null() {
                let mut position: std___cpp2rust_tree_iterator_S__true_ = {
                    std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_S_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , )
                };
                {
                    std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , )
                };
                __return.write((
                    Rc::new(RefCell::new((position).clone())),
                    Rc::new(RefCell::new(false)),
                ));
                return;
            }
            __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __insert_hint(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_S__true_,
        mut node: Ptr<std___cpp2rust_tree_node_S_>,
    ) -> std___cpp2rust_tree_iterator_S__true_ {
        let this = this.as_pointer();
        {
            return {
                temporary!(__tmp_3: Value<(Value<std___cpp2rust_tree_iterator_S__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ( *( *temporary!(__tmp_3,   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_3.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, header_).cloned(), parent)
            .write(Ptr::<std___cpp2rust_tree_link>::null());
        field!(field!(this, header_).cloned(), left).write(field!(this, header_).cloned());
        field!(field!(this, header_).cloned(), right).write(field!(this, header_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __destroy(this: LvalueRef<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        let this = this.as_pointer();
        'loop_: while !((link).is_null()) {
            {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , )
            };
            let mut left: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
            {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_S_>(offset_of_field!(std___cpp2rust_tree_node_S_, __base))) , )
            };
            link = (left).clone();
        }
    }
    fn __copy(
        this: LvalueRef<Self>,
        mut from: Ptr<std___cpp2rust_tree_link>,
        mut parent: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.as_pointer();
        let mut top: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
        'loop_: while !((from).is_null()) {
            let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__new_77_const_struct_S_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_S_>(offset_of_field!(std___cpp2rust_tree_node_S_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
            field!(link, red).write(field!(from, red).read());
            field!(link, parent).write((parent).clone());
            if (top).is_null() {
                top = (link).clone();
            } else {
                field!(parent, left).write((link).clone());
            }
            let __rhs = {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , )
            };
            field!(link, right).write(__rhs);
            parent = (link).clone();
            from = field!(from, left).cloned();
        }
        return top;
    }
    fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        if field!(other, size_).read() == 0_usize {
            return;
        }
        let __rhs = {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , )
        };
        field!(field!(this, header_).cloned(), parent).write(__rhs);
        field!(field!(this, header_).cloned(), left)
            .write(field!(field!(this, header_).cloned(), parent).cloned());
        'loop_: while !((field!(field!(field!(this, header_).cloned(), left).cloned(), left)
            .cloned())
        .is_null())
        {
            field!(field!(this, header_).cloned(), left).write(
                field!(field!(field!(this, header_).cloned(), left).cloned(), left).cloned(),
            );
        }
        field!(field!(this, header_).cloned(), right)
            .write(field!(field!(this, header_).cloned(), parent).cloned());
        'loop_: while !((field!(
            field!(field!(this, header_).cloned(), right).cloned(),
            right
        )
        .cloned())
        .is_null())
        {
            field!(field!(this, header_).cloned(), right).write(
                field!(
                    field!(field!(this, header_).cloned(), right).cloned(),
                    right
                )
                .cloned(),
            );
        }
        field!(this, size_).write(field!(other, size_).read());
    }
    pub fn insert_43_const_struct_S_ptr_0(
        this: LvalueRef<Self>,
        mut first: Ptr<S>,
        mut last: Ptr<S>,
    ) {
        let this = this.as_pointer();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                {
                    std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::insert_40 ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   , LvalueRef ::bind ( (first ).clone() ) , )
                };
            }
            first.prefix_inc();
        }
    }
    fn __new_77_const_struct_S_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Const<S>>,
    ) -> Ptr<std___cpp2rust_tree_node_S_> {
        let this = this.const_cast();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_1(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_77_struct_S(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<S>,
    ) -> Ptr<std___cpp2rust_tree_node_S_> {
        let this = this.const_cast();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __lower_bound_81_struct_S(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<S>>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.const_cast();
        let key = key.const_cast();
        let mut bound: Ptr<std___cpp2rust_tree_link> = field!(this, header_).cloned();
        let mut link: Ptr<std___cpp2rust_tree_link> =
            field!(field!(this, header_).cloned(), parent).cloned();
        'loop_: while !((link).is_null()) {
            if !({
                std_less_S_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , )
            }) {
                bound = (link).clone();
                link = field!(link, left).cloned();
            } else {
                link = field!(link, right).cloned();
            }
        }
        return bound;
    }
}
impl Destructible
    for std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , )
        };
        field!(this, header_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >{
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::clear ( LvalueRef::bind(this.clone()) , )
            };
            field!(this, compare_).write(field!(other, compare_).read());
            {
                __cpp2rust_copy_allocator_14(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            };
            {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_
{
    fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >, ) -> LvalueRef<std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ >{
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::clear ( LvalueRef::bind(this.clone()) , )
            };
            if {
                __cpp2rust_takes_memory_10(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_12(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                swap(
                    (field_ptr!(this, header_)).bind_lvalue(),
                    (field_ptr!(other, header_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                {
                    std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
            field!(this, compare_).write(field!(other, compare_).read());
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_S__std_less_S___std_allocator_S__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_ , }
impl std_set_S__std_less_S___std_allocator_S__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_S__std_less_S___std_allocator_S__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_S__std_less_S___std_allocator_S__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<S>>) {
        let __a0 = __a0.as_pointer();
        std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_ , }
impl std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
pub fn operator_lt_25(
    a: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    b: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { *(*a.upgrade().deref()).0.borrow() } < { *(*b.upgrade().deref()).0.borrow() };
}
pub fn operator_eq_26(a: LvalueRef<Const<Vec<i8>>>, b: LvalueRef<Const<Vec<i8>>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
pub fn operator_lt_16(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, v).read() } > { field!(b, v).read() };
}
pub fn operator_add_27(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.const_cast();
    let b = b.const_cast();
    return S {
        v: ({ field!(a, v).read() } + { field!(b, v).read() }),
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, std_multiset_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___::constructor_1());
    let p: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    {
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::insert_37 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( p .as_pointer() ) , )
    };
    (*(*p.borrow()).1.borrow_mut()) = 1;
    {
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::insert_37 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( p .as_pointer() ) , )
    };
    {
        temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" ,  *(  * ( { std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____false_::begin_18 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ) }   )))) , ) } ) .upgrade().deref()   ).1.borrow()  )
    };
    object!(mut v, CxxVector<Vec<i8>>, |v| {
        temporary!(__tmp_5: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            v,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (match (
                temporary!(__tmp_7, {
                    temporary!(__tmp_8 = Rc::new(RefCell::new((v).begin())));
                    temporary!(__tmp_9 = Rc::new(RefCell::new((v).end())));
                    find_28(
                        __tmp_7.as_pointer(),
                        ParameterObject::bind(__tmp_8.as_pointer()),
                        ParameterObject::bind(__tmp_9.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"b"),
                    )
                }),
                temporary!(__tmp_11 = Rc::new(RefCell::new((v).begin()))),
            ) {
                (__tmp_6, __tmp_10) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_6).clone()).bind_lvalue_const(),
                            ((__tmp_10).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (match (
                temporary!(
                    __tmp_13,
                    match (
                        temporary!(__tmp_15 = Rc::new(RefCell::new((v).begin()))),
                        temporary!(__tmp_17 = Rc::new(RefCell::new((v).end()))),
                        temporary!(
                            __tmp_19 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ),
                    ) {
                        (__tmp_14, __tmp_16, __tmp_18) => {
                            {
                                let __it = ((__tmp_14).clone()).bind_parameter_object();
                                let __last = ((__tmp_16).clone()).bind_parameter_object();
                                let __value = <Vec<i8>>::reference_from(
                                    ((__tmp_18).clone()).bind_lvalue_const(),
                                );
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    __value.clone(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    __tmp_13.as_pointer(),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ),
                temporary!(__tmp_21 = Rc::new(RefCell::new((v).begin()))),
            ) {
                (__tmp_12, __tmp_20) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_12).clone()).bind_lvalue_const(),
                            ((__tmp_20).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    object!(t, std_set_S__std_less_S___std_allocator_S__, |t| {
        temporary!(__tmp_23: Value<Box<[ S ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_22: Value<CxxInitializerList<S> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_S__std_less_S___std_allocator_S__::constructor_11(
            t.clone(),
            ParameterObject::bind(temporary!(
                __tmp_22 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_23 =
                            Rc::new(RefCell::new(Box::<[_]>::from([S { v: 1 }, S { v: 2 },])))
                    )
                    .decay(),
                    2
                )))
            )),
        )
    });
    {
        temporary!(__tmp_24: Value<std___cpp2rust_tree_iterator_S__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , field!(  { std___cpp2rust_tree_iterator_S__true_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(  { std___cpp2rust_tree_S__S__std___cpp2rust_key_of_set_S___std_less_S___std_allocator_S___true_::begin_18 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) }   )))) , ) }   , v).read() )
    };
    0
}
pub fn find_28(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: Ptr<i8>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(match (
        (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
    ) {
        (__tmp_25,) => (value).with_c_str(|__s| {
            (*__tmp_25.upgrade().deref())[..(*__tmp_25.upgrade().deref()).len().saturating_sub(1)]
                == *__s
        }),
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn allocator_allocate_29(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_30(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_destroy_33(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_S__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_S__true_ {
    type IndirectionResult = LvalueRef<Const<S>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<S>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_S__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_S__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_S__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_S__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
