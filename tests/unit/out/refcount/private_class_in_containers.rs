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
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Pool_Item__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__false__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Pool_Item__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base: std___cpp2rust_deque_iterator_Pool_Item__true_,
    ) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Pool_Item> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_deque_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(field!(this, base_).cloned()));
        std___cpp2rust_deque_iterator_Pool_Item__true_::operator_dec_9(LvalueRef::bind(
            position.as_pointer(),
        ));
        {
            return ({
                std___cpp2rust_deque_iterator_Pool_Item__true_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .const_cast();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__> {
        let this = this.as_pointer();
        std___cpp2rust_deque_iterator_Pool_Item__true_::operator_dec_9(LvalueRef::bind(
            field_ptr!(this, base_),
        ));
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Pool_Item_ptr__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__false__ {
    type DifferenceType = isize;
    type ValueType = Ptr<Pool_Item>;
    type Pointer = Ptr<Ptr<Pool_Item>>;
    type Reference = LvalueRef<Ptr<Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__true__ {
    type DifferenceType = isize;
    type ValueType = Ptr<Pool_Item>;
    type Pointer = Ptr<Ptr<Pool_Item>>;
    type Reference = LvalueRef<Const<Ptr<Pool_Item>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_Pool_Key__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_Pool_Key__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_Pool_Key__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_Pool_Key__true__ {
    type DifferenceType = isize;
    type ValueType = Pool_Key;
    type Pointer = Ptr<Pool_Key>;
    type Reference = LvalueRef<Const<Pool_Key>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false__ { type DifferenceType = isize ; type ValueType = (Value<Pool_Key>, Value<Pool_Mode>) ; type Pointer = Ptr< (Value<Pool_Key>, Value<Pool_Mode>) > ; type Reference = LvalueRef<(Value<Pool_Key>, Value<Pool_Mode>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true__ { type DifferenceType = isize ; type ValueType = (Value<Pool_Key>, Value<Pool_Mode>) ; type Pointer = Ptr< (Value<Pool_Key>, Value<Pool_Mode>) > ; type Reference = LvalueRef<Const<(Value<Pool_Key>, Value<Pool_Mode>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_Pool_Item__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__false__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_Pool_Item__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__true__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<Pool_Item>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<Pool_Item> >, ) { let base = base.as_pointer(); Constructor::construct( field_ptr!(this, base_) , (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Pool_Item> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< Pool_Item > { let this = this.const_cast(); object!(position,  RandomAccessIterator<Pool_Item>  , |position| Constructor::construct( position.clone() , ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((position .as_pointer() ).bind_lvalue()).as_pointer() ;
{ return  (Indirection::indirection((position .as_pointer() ).bind_lvalue_const())).const_cast()   ;
} panic!("ub: non-void function does not return a value") } pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ > { let this = this.as_pointer(); PrefixDecrement::prefix_decrement((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ { type DifferenceType = isize ; type ValueType = Pool_Item ; type Pointer = Ptr< Pool_Item > ; type Reference = LvalueRef<Const<Pool_Item >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_deque_iterator_Pool_Item__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_deque_iterator_Pool_Item__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::base(
                        LvalueRef::bind((a).clone()),
                    )
                }))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::base(
                        LvalueRef::bind((b).clone()),
                    )
                }))
            );
            operator_ne_1(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        }
    };
}
pub fn operator_ne_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<Pool_Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Pool_Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_2,   { std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_3,   { std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) }   )).bind_lvalue_const())
    };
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
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<i32>,
) -> Ptr<Pool_Item> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<Pool_Item as ZeroInitialization>::zero_init());
            Pool_Item::constructor_1(__p.clone(), args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    args: RvalueRef<Ptr<Pool_Item>>,
) -> Ptr<Ptr<Pool_Item>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    args: RvalueRef<Pool_Key>,
) -> Ptr<std___cpp2rust_tree_node_Pool_Key_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_Pool_Key_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_Pool_Key_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Pool_Key>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: RvalueRef<Pool_Item>,
) -> Ptr<std___cpp2rust_list_node_Pool_Item_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_Pool_Item_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_list_node_Pool_Item_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: RvalueRef<Pool_Item>,
) -> Ptr<Pool_Item> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(*args.upgrade().deref());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
    args: LvalueRef<Const<(Value<Pool_Key>, Value<Pool_Mode>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
    args: RvalueRef<(Value<Pool_Key>, Value<Pool_Mode>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<Const<Pool_Item>>,
) -> Ptr<Pool_Item> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(*args.upgrade().deref());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    args: LvalueRef<Const<Pool_Key>>,
) -> Ptr<std___cpp2rust_tree_node_Pool_Key_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_Pool_Key_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_Pool_Key_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    args: LvalueRef<Const<Ptr<Pool_Item>>>,
) -> Ptr<Ptr<Pool_Item>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<Const<Pool_Item>>,
) -> Ptr<std___cpp2rust_list_node_Pool_Item_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_Pool_Item_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_list_node_Pool_Item_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_15(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<i32>,
) -> Ptr<Pool_Item> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_3(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_16(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    args: RvalueRef<Ptr<Pool_Item>>,
) -> Ptr<Ptr<Pool_Item>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_4(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_17(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: RvalueRef<Pool_Item>,
) -> Ptr<Pool_Item> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_8(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_18(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<Const<Pool_Item>>,
) -> Ptr<Pool_Item> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_11(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    args: LvalueRef<Const<Ptr<Pool_Item>>>,
) -> Ptr<Ptr<Pool_Item>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_13(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_20(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    mut object: Ptr<Pool_Item>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    mut object: Ptr<Ptr<Pool_Item>>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    mut object: Ptr<std___cpp2rust_tree_node_Pool_Key_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    mut object: Ptr<std___cpp2rust_list_node_Pool_Item_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_25(
    __return: Ptr<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_26(
    __return: Ptr<CxxAllocator<Pool_Item>>,
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_27(
    __return: Ptr<CxxAllocator<Pool_Key>>,
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_28(
    __return: Ptr<CxxAllocator<Ptr<Pool_Item>>>,
    allocator: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_29(
    a: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_30(
    a: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_31(
    a: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_32(
    a: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    b: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_33(
    a: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_34(
    a: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_35(
    a: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_36(
    a: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    b: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_37(
    allocator: LvalueRef<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>,
    other: LvalueRef<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_38(
    allocator: LvalueRef<CxxAllocator<Pool_Item>>,
    other: LvalueRef<CxxAllocator<Pool_Item>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_39(
    allocator: LvalueRef<CxxAllocator<Pool_Key>>,
    other: LvalueRef<CxxAllocator<Pool_Key>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_40(
    allocator: LvalueRef<CxxAllocator<Ptr<Pool_Item>>>,
    other: LvalueRef<CxxAllocator<Ptr<Pool_Item>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_41(
    a: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_42(
    a: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
    b: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_43(
    allocator: LvalueRef<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_44(
    allocator: LvalueRef<CxxAllocator<Pool_Item>>,
    other: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_45(
    allocator: LvalueRef<CxxAllocator<Pool_Key>>,
    other: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_46(
    allocator: LvalueRef<CxxAllocator<Ptr<Pool_Item>>>,
    other: LvalueRef<Const<CxxAllocator<Ptr<Pool_Item>>>>,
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
pub struct std_less_Pool_Key_ {}
impl std_less_Pool_Key_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Pool_Key>>,
        b: LvalueRef<Const<Pool_Key>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            Pool_Key::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_Pool_Key_ {}
impl std___cpp2rust_key_of_set_Pool_Key_ {
    pub fn key(value: LvalueRef<Const<Pool_Key>>) -> LvalueRef<Const<Pool_Key>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_ {}
impl std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_ {
    pub fn key(
        value: LvalueRef<Const<(Value<Pool_Key>, Value<Pool_Mode>)>>,
    ) -> LvalueRef<Const<Pool_Key>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_Pool_Key_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<Pool_Key>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_Pool_Key_>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<Pool_Key>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_Pool_Key_ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<Pool_Key> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_22 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { __node_ : Ptr::<std___cpp2rust_tree_node_Pool_Key_>::null() , __allocator_ : Ptr::<CxxAllocator<Pool_Key>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_23 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_Pool_Key__true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { position : <std___cpp2rust_tree_iterator_Pool_Key__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { position : <std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Pool_Item__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Pool_Item>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item__false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<Pool_Item>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Pool_Item> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item__false_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Pool_Item__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Pool_Item>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<Pool_Item>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_dec_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item__true_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Ptr<Pool_Item>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<Ptr<Pool_Item>>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Ptr<Pool_Item>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
    type DifferenceType = isize;
    type ValueType = Ptr<Pool_Item>;
    type Pointer = Ptr<Ptr<Pool_Item>>;
    type Reference = LvalueRef<Ptr<Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Ptr<Pool_Item>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<Ptr<Pool_Item>>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Ptr<Pool_Item>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
    type DifferenceType = isize;
    type ValueType = Ptr<Pool_Item>;
    type Pointer = Ptr<Ptr<Pool_Item>>;
    type Reference = LvalueRef<Const<Ptr<Pool_Item>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_47(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_48(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_49(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_Pool_Item__std_allocator_Pool_Item__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Pool_Item>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Pool_Item>,
}
impl std_deque_Pool_Item__std_allocator_Pool_Item__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<Pool_Item>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_Pool_Item__std_allocator_Pool_Item__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<Pool_Item>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_26(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_Pool_Item__std_allocator_Pool_Item__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_Pool_Item__std_allocator_Pool_Item__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: RvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let other = other.as_pointer();
        field!(this, slots_).write(field!(other, slots_).cloned());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, first_).write(field!(other, first_).read());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        field!(other, slots_).write(Ptr::<Ptr<Pool_Item>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        return {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.const_cast();
        return {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        return {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.const_cast();
        return {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__const_iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn rbegin_26(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::constructor_2(
                __v.as_pointer(),
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(
                        this.clone(),
                    ))
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_29(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::constructor_2(
                __v.as_pointer(),
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(
                        this.clone(),
                    ))
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Pool_Item> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn operator_index_38(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<Pool_Item>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn front_42(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_deque_Pool_Item__std_allocator_Pool_Item__::operator_index_38(
                    LvalueRef::bind((this).clone()),
                    0_usize,
                )
            })
            .const_cast(),
        );
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<Pool_Item> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_Pool_Item__std_allocator_Pool_Item__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    (field!(this, size_).read()).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Pool_Item>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__link_back(
                LvalueRef::bind(this.clone()),
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::__new_63_const_struct_Pool_Item_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
                },
            )
        };
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<Pool_Item>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__link_back(
                LvalueRef::bind(this.clone()),
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::__new_63_struct_Pool_Item(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                },
            )
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_Pool_Item__std_allocator_Pool_Item__::pop_front(LvalueRef::bind(
                    this.clone(),
                ))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<Pool_Item>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_20(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_30(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            {
                std_deque_Pool_Item__std_allocator_Pool_Item__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_Pool_Item__false_> =
                    Rc::new(RefCell::new({
                        std_deque_Pool_Item__std_allocator_Pool_Item__::begin_19(LvalueRef::bind(
                            (other).clone(),
                        ))
                    }));
                'loop_: while {
                    temporary!(__tmp_4: Value<std___cpp2rust_deque_iterator_Pool_Item__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_4 = Rc::new(RefCell::new({
                                std_deque_Pool_Item__std_allocator_Pool_Item__::end_22(
                                    LvalueRef::bind((other).clone()),
                                )
                            }))
                        );
                        operator_ne_48(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_4.as_pointer()),
                        )
                    }
                } {
                    'for_body: {
                        {
                            std_deque_Pool_Item__std_allocator_Pool_Item__::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_Pool_Item__false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , )
                        };
                    }
                    std___cpp2rust_deque_iterator_Pool_Item__false_::operator_inc_7(
                        LvalueRef::bind(position.as_pointer()),
                    );
                }
            }
            ({
                std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(
                    (other).clone(),
                ))
            });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_Pool_Item__false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_Pool_Item__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_Pool_Item__true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<Pool_Item>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<Pool_Item>::null())
                .collect::<Box<[Ptr<Pool_Item>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<Pool_Item>) {
        let this = this.as_pointer();
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__reserve_one(LvalueRef::bind(
                this.clone(),
            ))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_Pool_Item__true_,
        last: std___cpp2rust_deque_iterator_Pool_Item__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < field!(this, size_).read())
            && ({
                operator_ne_1(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        {
            let __rhs = *({
                std___cpp2rust_deque_iterator_Pool_Item__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .upgrade()
            .deref();
            ({
                std_deque_Pool_Item__std_allocator_Pool_Item__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    assigned,
                )
            })
            .as_pointer()
            .write(__rhs);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_Pool_Item__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        'loop_: while field!(this, size_).read() > assigned {
            {
                std_deque_Pool_Item__std_allocator_Pool_Item__::pop_back(LvalueRef::bind(
                    this.clone(),
                ))
            };
        }
        ({
            std_deque_Pool_Item__std_allocator_Pool_Item__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true_ ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
        });
    }
    pub fn emplace_back_47_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<i32>,
    ) -> LvalueRef<Pool_Item> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__link_back(
                LvalueRef::bind(this.clone()),
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::__new_63_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((args).clone()),
                    )
                },
            )
        };
        return LvalueRef::bind(
            ({
                std_deque_Pool_Item__std_allocator_Pool_Item__::back_43(LvalueRef::bind(
                    this.clone(),
                ))
            })
            .as_pointer(),
        );
    }
    fn __new_63_int_ref(this: LvalueRef<Self>, args: LvalueRef<i32>) -> Ptr<Pool_Item> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_15(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_struct_Pool_Item(
        this: LvalueRef<Self>,
        args: RvalueRef<Pool_Item>,
    ) -> Ptr<Pool_Item> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_17(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_const_struct_Pool_Item_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Pool_Item>>,
    ) -> Ptr<Pool_Item> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_18(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_Pool_Item__true_,
        last: std___cpp2rust_deque_iterator_Pool_Item__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_1(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_deque_Pool_Item__std_allocator_Pool_Item__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_Pool_Item__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            };
            std___cpp2rust_deque_iterator_Pool_Item__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_Pool_Item__std_allocator_Pool_Item__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_Pool_Item__std_allocator_Pool_Item__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_Pool_Item__std_allocator_Pool_Item__>>,
    ) -> LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_41(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(
                        this.clone(),
                    ))
                };
            }
            ({
                __cpp2rust_copy_allocator_44(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_deque_Pool_Item__std_allocator_Pool_Item__::assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(this.clone()) ,   { std_deque_Pool_Item__std_allocator_Pool_Item__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_Pool_Item__std_allocator_Pool_Item__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_Pool_Item__std_allocator_Pool_Item__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) -> LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_34(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_38(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_deque_Pool_Item__std_allocator_Pool_Item__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Ptr<Pool_Item>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Ptr<Pool_Item>>,
}
impl std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<Ptr<Pool_Item>>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<Ptr<Pool_Item>>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_28(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: RvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) {
        let other = other.as_pointer();
        field!(this, slots_).write(field!(other, slots_).cloned());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, first_).write(field!(other, first_).read());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        field!(other, slots_).write(Ptr::<Ptr<Ptr<Pool_Item>>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
        let this = this.as_pointer();
        return {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
        let this = this.const_cast();
        return {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
        let this = this.as_pointer();
        return {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
        let this = this.const_cast();
        return {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__const_iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Ptr<Pool_Item>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Ptr<Pool_Item>>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__link_back(
                LvalueRef::bind(this.clone()),
                {
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__new_63_struct_Pool_Item_ptrconst_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
                },
            )
        };
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<Ptr<Pool_Item>>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__link_back(
                LvalueRef::bind(this.clone()),
                {
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__new_63_struct_Pool_Item_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
                },
            )
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::pop_front(LvalueRef::bind(
                    this.clone(),
                ))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<Ptr<Pool_Item>>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_21(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_32(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_> =
                    Rc::new(RefCell::new({
                        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_19(
                            LvalueRef::bind((other).clone()),
                        )
                    }));
                'loop_: while {
                    temporary!(__tmp_5: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_5 = Rc::new(RefCell::new({
                                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_22(
                                    LvalueRef::bind((other).clone()),
                                )
                            }))
                        );
                        operator_ne_49(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_5.as_pointer()),
                        )
                    }
                } {
                    'for_body: {
                        {
                            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , )
                        };
                    }
                    std___cpp2rust_deque_iterator_Pool_Item_ptr__false_::operator_inc_7(
                        LvalueRef::bind(position.as_pointer()),
                    );
                }
            }
            ({
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(
                    (other).clone(),
                ))
            });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_Pool_Item_ptr__false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<Ptr<Pool_Item>>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<Ptr<Pool_Item>>::null())
                .collect::<Box<[Ptr<Ptr<Pool_Item>>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<Ptr<Pool_Item>>) {
        let this = this.as_pointer();
        {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__reserve_one(LvalueRef::bind(
                this.clone(),
            ))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
        last: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> =
            Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < field!(this, size_).read())
            && ({
                operator_ne_47(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        {
            let __rhs = ({
                std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read();
            ({
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    assigned,
                )
            })
            .as_pointer()
            .write(__rhs);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        'loop_: while field!(this, size_).read() > assigned {
            {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::pop_back(LvalueRef::bind(
                    this.clone(),
                ))
            };
        }
        ({
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true_ ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
        });
    }
    fn __new_63_struct_Pool_Item_ptr(
        this: LvalueRef<Self>,
        args: RvalueRef<Ptr<Pool_Item>>,
    ) -> Ptr<Ptr<Pool_Item>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_16(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_struct_Pool_Item_ptrconst_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Ptr<Pool_Item>>>,
    ) -> Ptr<Ptr<Pool_Item>> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_19(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
        last: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> =
            Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_47(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            };
            std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(
                this.clone(),
            ))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>>,
    ) -> LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_42(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(
                        this.clone(),
                    ))
                };
            }
            ({
                __cpp2rust_copy_allocator_46(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true__0 ( LvalueRef::bind(this.clone()) ,   { std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) -> LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(
                    this.clone(),
                ))
            };
            if {
                __cpp2rust_takes_memory_36(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_40(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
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
impl std___cpp2rust_list_node_Pool_Item_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<Pool_Item>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(*args.upgrade().deref());
    }
}
impl std___cpp2rust_list_node_Pool_Item_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<Pool_Item>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(*args.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_Pool_Item_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(4)]
    pub value: Pool_Item,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_Pool_Item__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_Pool_Item__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Pool_Item> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_Pool_Item_>(offset_of_field!(
                    std___cpp2rust_list_node_Pool_Item_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Pool_Item__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_Pool_Item__false_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_Pool_Item__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__false_>>,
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
pub struct std___cpp2rust_list_iterator_Pool_Item__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_Pool_Item__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_Pool_Item_>(offset_of_field!(
                    std___cpp2rust_list_node_Pool_Item_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Pool_Item__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_Pool_Item__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_Pool_Item__true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = Ptr<Pool_Item>;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_50(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_51(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_52(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_Pool_Item__std_allocator_Pool_Item__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Pool_Item>,
}
impl std_list_Pool_Item__std_allocator_Pool_Item__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        {
            std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_Pool_Item__std_allocator_Pool_Item__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_26(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_Pool_Item__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_Pool_Item__std_allocator_Pool_Item__::insert_52_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_Pool_Item__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { std_list_Pool_Item__std_allocator_Pool_Item__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std_list_Pool_Item__std_allocator_Pool_Item__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_Pool_Item__std_allocator_Pool_Item__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            }
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: RvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let other = other.as_pointer();
        field!(this, end_).write(field!(other, end_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_list_link>::default());
        field!(other, end_).write(__rhs);
        {
            std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind((other).clone()))
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_Pool_Item__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__true_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_Pool_Item__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__true_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<Pool_Item>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_Pool_Item__std_allocator_Pool_Item__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({
                    std_list_Pool_Item__std_allocator_Pool_Item__::__new_75_struct_Pool_Item(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        let mut next: Ptr<std___cpp2rust_list_link> = field!(position.__link_, next).cloned();
        {
            std_list_Pool_Item__std_allocator_Pool_Item__::__delete(
                LvalueRef::bind(this.clone()),
                {
                    std_list_Pool_Item__std_allocator_Pool_Item__::__unlink(
                        LvalueRef::bind(this.clone()),
                        (position.__link_).clone(),
                    )
                },
            )
        };
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                __v.as_pointer(),
                (next).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_55(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_Pool_Item__true_,
        last: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_51(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                temporary!(__tmp_8: Value<std___cpp2rust_list_iterator_Pool_Item__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_7: Value<std___cpp2rust_list_iterator_Pool_Item__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (first.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_7,
                        std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                            __tmp_7.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_8 = Rc::new(RefCell::new({
                                    std_list_Pool_Item__std_allocator_Pool_Item__::erase_54(
                                        LvalueRef::bind(this.clone()),
                                        { (*first.borrow()).clone() },
                                    )
                                }))
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(__v.as_pointer(), {
                (*last.borrow()).__link_.clone()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_Pool_Item__std_allocator_Pool_Item__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_Pool_Item_>(offset_of_field!(
                            std___cpp2rust_list_node_Pool_Item_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_Pool_Item_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_24(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_30(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            swap(
                (field_ptr!(this, end_)).bind_lvalue(),
                (field_ptr!(other, end_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new({
                    std_list_Pool_Item__std_allocator_Pool_Item__::begin_19(LvalueRef::bind(
                        (other).clone(),
                    ))
                }));
            'loop_: while {
                temporary!(__tmp_9: Value<std___cpp2rust_list_iterator_Pool_Item__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_9 = Rc::new(RefCell::new({
                            std_list_Pool_Item__std_allocator_Pool_Item__::end_22(LvalueRef::bind(
                                (other).clone(),
                            ))
                        }))
                    );
                    operator_ne_52(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_9.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    {
                        std_list_Pool_Item__std_allocator_Pool_Item__::push_back_45(
                            LvalueRef::bind(this.clone()),
                            RvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_Pool_Item__false_::operator_deref(
                                        LvalueRef::bind(position.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                            ),
                        )
                    };
                }
                std___cpp2rust_list_iterator_Pool_Item__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({
            std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind((other).clone()))
        });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_Pool_Item_> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_Pool_Item_>(offset_of_field!(
                std___cpp2rust_list_node_Pool_Item_,
                __base
            ))
        });
    }
    pub fn assign_15_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_Pool_Item__true_,
        last: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(last));
        let position: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
            Rc::new(RefCell::new({
                std_list_Pool_Item__std_allocator_Pool_Item__::begin_19(LvalueRef::bind(
                    this.clone(),
                ))
            }));
        'loop_: while {
            temporary!(__tmp_10: Value<std___cpp2rust_list_iterator_Pool_Item__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new({
                        std_list_Pool_Item__std_allocator_Pool_Item__::end_22(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                operator_ne_52(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            }) && ({
                operator_ne_51(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        } {
            let __rhs = *({
                std___cpp2rust_list_iterator_Pool_Item__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .upgrade()
            .deref();
            ({
                std___cpp2rust_list_iterator_Pool_Item__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer()
            .write(__rhs);
            std___cpp2rust_list_iterator_Pool_Item__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            std___cpp2rust_list_iterator_Pool_Item__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        if {
            operator_eq_50(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                temporary!(__tmp_11: Value<std___cpp2rust_list_iterator_Pool_Item__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_Pool_Item__std_allocator_Pool_Item__::erase_55(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(position.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_11 = Rc::new(RefCell::new({
                                        std_list_Pool_Item__std_allocator_Pool_Item__::end_22(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_12: Value<std___cpp2rust_list_iterator_Pool_Item__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_Pool_Item__std_allocator_Pool_Item__::insert_52_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_Pool_Item__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(  { std_list_Pool_Item__std_allocator_Pool_Item__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
                }
            };
        }
    }
    pub fn insert_52_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_Pool_Item__true_,
        first: std___cpp2rust_list_iterator_Pool_Item__true_,
        last: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
            Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while {
            operator_ne_51(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_list_Pool_Item__std_allocator_Pool_Item__::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_Pool_Item__std_allocator_Pool_Item__::__new_75_const_struct_Pool_Item_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_list_iterator_Pool_Item__true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).const_cast() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            };
            std___cpp2rust_list_iterator_Pool_Item__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_Pool_Item__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_struct_Pool_Item(
        this: LvalueRef<Self>,
        args: RvalueRef<Pool_Item>,
    ) -> Ptr<std___cpp2rust_list_node_Pool_Item_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_7(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75_const_struct_Pool_Item_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Pool_Item>>,
    ) -> Ptr<std___cpp2rust_list_node_Pool_Item_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_14(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_Pool_Item__std_allocator_Pool_Item__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_list_Pool_Item__std_allocator_Pool_Item__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_Pool_Item__std_allocator_Pool_Item__>>,
    ) -> LvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_41(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(
                        this.clone(),
                    ))
                };
            }
            ({
                __cpp2rust_copy_allocator_44(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_list_Pool_Item__std_allocator_Pool_Item__::assign_15_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(this.clone()) ,   { std_list_Pool_Item__std_allocator_Pool_Item__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_Pool_Item__std_allocator_Pool_Item__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_list_Pool_Item__std_allocator_Pool_Item__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__>,
    ) -> LvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_34(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_38(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                {
                    std_list_Pool_Item__std_allocator_Pool_Item__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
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
impl std___cpp2rust_tree_node_Pool_Key_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<Pool_Key>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(*args.upgrade().deref());
    }
}
impl std___cpp2rust_tree_node_Pool_Key_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<Pool_Key>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(*args.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_Pool_Key_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(4)]
    pub value: Pool_Key,
}
impl std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Pool_Key>, Value<Pool_Mode>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Pool_Key>, Value<Pool_Mode>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Pool_Key>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(*key.upgrade().deref());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write(<Pool_Mode>::default());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<Pool_Key>, Value<Pool_Mode>),
}
pub fn __cpp2rust_tree_next_53(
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
pub fn __cpp2rust_tree_previous_54(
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
pub fn __cpp2rust_tree_replace_55(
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
pub fn __cpp2rust_tree_rotate_left_56(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_55((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_57(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_55((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_58(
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
                    __cpp2rust_tree_rotate_left_56((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_57((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_57((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_56((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_Pool_Key__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_Pool_Key__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Key>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned())
                .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_Pool_Key_>(
                    offset_of_field!(std___cpp2rust_tree_node_Pool_Key_, __base)
                )),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_Pool_Key__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_53(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_Pool_Key__true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_53(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type DifferenceType = isize;
    type ValueType = Pool_Key;
    type Pointer = Ptr<Pool_Key>;
    type Reference = LvalueRef<Const<Pool_Key>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_Pool_Key__true_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<Pool_Key>, Value<Pool_Mode>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<Pool_Key>, Value<Pool_Mode>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
                        __base
                    ),
                )
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_53(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_53(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Pool_Key>, Value<Pool_Mode>);
    type Pointer = Ptr<(Value<Pool_Key>, Value<Pool_Mode>)>;
    type Reference = LvalueRef<(Value<Pool_Key>, Value<Pool_Mode>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<Pool_Key>, Value<Pool_Mode>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_53(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Pool_Key>, Value<Pool_Mode>);
    type Pointer = Ptr<(Value<Pool_Key>, Value<Pool_Mode>)>;
    type Reference = LvalueRef<Const<(Value<Pool_Key>, Value<Pool_Mode>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_59(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_Pool_Key__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_Pool_Key__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_60(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_61(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_Pool_Key_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Pool_Key>,
}
impl std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_Pool_Key_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_27 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_Pool_Key__true_>, Value<bool>) > , value: RvalueRef<Pool_Key >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__new_77_struct_Pool_Key ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Pool_Key >>, ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__lower_bound_81_struct_Pool_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_Pool_Key_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_13 = Rc::new(RefCell::new(  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_59 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_13.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__new_77_struct_Pool_Key ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_Pool_Key__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_Pool_Key__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Pool_Key >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_Pool_Key_>(offset_of_field!(std___cpp2rust_tree_node_Pool_Key_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_54 ( (parent ).clone() , ) }   ;
} return if   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_Pool_Key_ > , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_58 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_Pool_Key__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_Pool_Key__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_Pool_Key_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_Pool_Key__true_ =   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_Pool_Key__true_ , mut node : Ptr< std___cpp2rust_tree_node_Pool_Key_ > , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_14: Value<(Value<std___cpp2rust_tree_iterator_Pool_Key__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_14,   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_14.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_Pool_Key_>(offset_of_field!(std___cpp2rust_tree_node_Pool_Key_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__new_77_const_struct_Pool_Key_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_Pool_Key_>(offset_of_field!(std___cpp2rust_tree_node_Pool_Key_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_Pool_Key ( this: LvalueRef<Const<Self>> , args: RvalueRef<Pool_Key >, ) -> Ptr< std___cpp2rust_tree_node_Pool_Key_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_const_struct_Pool_Key_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Pool_Key >>, ) -> Ptr< std___cpp2rust_tree_node_Pool_Key_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_Pool_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_Pool_Key_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Pool_Key>, Value<Pool_Mode>)>,
}
impl std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_Pool_Key_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_25 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Pool_Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__lower_bound_81_struct_Pool_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_15 = Rc::new(RefCell::new(  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_61 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_15.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__new_77_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Pool_Key >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_54 ( (parent ).clone() , ) }   ;
} return if   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_58 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ =   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_17: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_17,   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_17.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__new_77_const_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_struct_Pool_Key ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Pool_Key >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Pool_Key>, Value<Pool_Mode>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Pool_Key>, Value<Pool_Mode>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_Pool_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_43 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_Pool_Key__Pool_Mode__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_Pool_Key_,
}
impl std_map_Pool_Key__Pool_Mode__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ , }
impl std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Pool_Key >, ) -> LvalueRef<Pool_Mode > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_19: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(( *( *temporary!(__tmp_19,   { std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_19.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>, Value<bool>) > , key: RvalueRef<Pool_Key >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::__try_emplace_18_struct_Pool_Key ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_struct_Pool_Key ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>, Value<bool>) > , key: RvalueRef<Pool_Key >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_20: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_20 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__new_77_struct_std___cpp2rust_mapped_struct_Pool_Key ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___ {
    #[offset(0)]
    #[byte_size(40)]
    c: std_deque_Pool_Item__std_allocator_Pool_Item__,
}
impl std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_1(field_ptr!(this, c));
    }
    pub fn front_12(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_deque_Pool_Item__std_allocator_Pool_Item__::front_42(LvalueRef::bind(
                    field_ptr!(this, c),
                ))
            })
            .const_cast(),
        );
    }
    pub fn push_16(this: LvalueRef<Self>, value: RvalueRef<Pool_Item>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::push_back_46(
                LvalueRef::bind(field_ptr!(this, c)),
                RvalueRef::bind((value).clone()),
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___>>,
    ) {
        let _a0 = _a0.const_cast();
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_7(
            field_ptr!(this, c),
            LvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        _a0: RvalueRef<std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_9(
            field_ptr!(this, c),
            RvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ , }
impl std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
pub type Pool_Mode = u32;
pub const Pool_Mode_kSmall: Pool_Mode = 0;
pub const Pool_Mode_kBig: Pool_Mode = 1;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Pool_Item {
    #[offset(0)]
    pub i: i32,
}
impl Pool_Item {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, i).write(i);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Pool_Key {
    #[offset(0)]
    pub k: i32,
}
impl Pool_Key {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Pool_Key>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, k).read() } < { field!(o, k).read() };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(216)]
pub struct Pool { #[offset(0)] #[byte_size(40)] items_ : std_deque_Pool_Item__std_allocator_Pool_Item__ , #[offset(40)] #[byte_size(40)] writers_ : std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ , #[offset(80)] #[byte_size(24)] set_ : std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__ , #[offset(104)] #[byte_size(24)] map_ : std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ , #[offset(128)] #[byte_size(24)] list_ : std_list_Pool_Item__std_allocator_Pool_Item__ , #[offset(152)] #[byte_size(24)] vector_ : CxxVector<Pool_Item> , #[offset(176)] #[byte_size(40)] queue_ : std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___ , }
impl Pool {
    pub fn add(this: LvalueRef<Self>, i: i32) {
        let this = this.as_pointer();
        let i: Value<i32> = Rc::new(RefCell::new(i));
        {
            std_deque_Pool_Item__std_allocator_Pool_Item__::emplace_back_47_int_ref(
                LvalueRef::bind(field_ptr!(this, items_)),
                LvalueRef::bind(i.as_pointer()),
            )
        };
        {
            temporary!(__tmp_21: Value<Ptr< Pool_Item > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, writers_);
                temporary!(
                    __tmp_21 = Rc::new(RefCell::new(
                        ({
                            std_deque_Pool_Item__std_allocator_Pool_Item__::back_43(
                                LvalueRef::bind(field_ptr!(this, items_)),
                            )
                        })
                        .as_pointer()
                    ))
                );
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::push_back_46(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_21.as_pointer()),
                )
            }
        };
        {
            temporary!(__tmp_22: Value<Pool_Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(
                    Value<std___cpp2rust_tree_iterator_Pool_Key__true_>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    temporary!(__tmp_22 = Rc::new(RefCell::new(Pool_Key { k: (*i.borrow()) })));
                    std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::insert_38 ( LvalueRef::bind(field_ptr!(field_ptr!(this , set_) , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_22.as_pointer() ) , )
                };
            }
        };
        {
            temporary!(__tmp_23: Value<Pool_Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { temporary!(__tmp_23 = Rc::new(RefCell::new(Pool_Key { k : (*i.borrow()) , } ))); std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ :: operator_index_5 ( LvalueRef::bind(field_ptr!(this , map_) ) , RvalueRef ::bind ( __tmp_23.as_pointer() ) , ) }   ).as_pointer() .write( Pool_Mode_kBig )
        };
        {
            temporary!(__tmp_24: Value<Pool_Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, list_);
                temporary!(
                    __tmp_24,
                    Pool_Item::constructor_1(__tmp_24.as_pointer(), { *i.borrow() })
                );
                std_list_Pool_Item__std_allocator_Pool_Item__::push_back_45(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_24.as_pointer()),
                )
            }
        };
        CxxVector::push_back((field_ptr!(this, vector_)).bind_lvalue(), {
            let __v: Value<Pool_Item> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pool_Item::constructor_1(__v.as_pointer(), { *i.borrow() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        {
            temporary!(__tmp_25: Value<Pool_Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, queue_);
                temporary!(
                    __tmp_25,
                    Pool_Item::constructor_1(__tmp_25.as_pointer(), { *i.borrow() })
                );
                std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::push_16(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_25.as_pointer()),
                )
            }
        };
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        let mut s: i32 = 0;
        {
            let it: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__> =
                Rc::new(RefCell::new({
                    std_deque_Pool_Item__std_allocator_Pool_Item__::rbegin_26(LvalueRef::bind(
                        field_ptr!(this, items_),
                    ))
                }));
            'loop_: while {
                temporary!(__tmp_26: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_26 = Rc::new(RefCell::new({
                            std_deque_Pool_Item__std_allocator_Pool_Item__::rend_29(
                                LvalueRef::bind(field_ptr!(this, items_)),
                            )
                        }))
                    );
                    operator_ne_0(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_26.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    s =   ( s * 10 ) + field!(  { std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   , i).read()   ;
                }
                std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ :: operator_inc_8 ( LvalueRef::bind(it .as_pointer() ) , ) ;
            }
        }
        {
            let __begin1: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> =
                Rc::new(RefCell::new({
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_20(
                        LvalueRef::bind(field_ptr!(this, writers_)),
                    )
                }));
            let __end1: Value<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> =
                Rc::new(RefCell::new({
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_23(LvalueRef::bind(
                        field_ptr!(this, writers_),
                    ))
                }));
            'loop_: while {
                operator_ne_47(
                    LvalueRef::bind(__begin1.as_pointer()),
                    LvalueRef::bind(__end1.as_pointer()),
                )
            } {
                'for_body: {
                    let mut w: Ptr<Pool_Item> = ({
                        std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_deref(
                            LvalueRef::bind(__begin1.as_pointer()),
                        )
                    })
                    .const_cast()
                    .read();
                    s += field!(w, i).read();
                }
                std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_inc_7(
                    LvalueRef::bind(__begin1.as_pointer()),
                );
            }
        }
        {
            let __begin1: Value<std___cpp2rust_tree_iterator_Pool_Key__true_> = Rc::new(
                RefCell::new({
                    std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::begin_19 ( LvalueRef::bind(field_ptr!(field_ptr!(this , set_) , __base) ) , )
                }),
            );
            let __end1: Value<std___cpp2rust_tree_iterator_Pool_Key__true_> = Rc::new(
                RefCell::new({
                    std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , set_) , __base) ) , )
                }),
            );
            'loop_: while {
                operator_ne_59(
                    LvalueRef::bind(__begin1.as_pointer()),
                    LvalueRef::bind(__end1.as_pointer()),
                )
            } {
                'for_body: {
                    let k: Ptr<Pool_Key> = ({
                        std___cpp2rust_tree_iterator_Pool_Key__true_::operator_deref(
                            LvalueRef::bind(__begin1.as_pointer()),
                        )
                    })
                    .const_cast();
                    s += field!(k, k).read();
                }
                std___cpp2rust_tree_iterator_Pool_Key__true_::operator_inc_6(LvalueRef::bind(
                    __begin1.as_pointer(),
                ));
            }
        }
        {
            let __begin1: Value<
                std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_,
            > = Rc::new(RefCell::new({
                std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::begin_19 ( LvalueRef::bind(field_ptr!(field_ptr!(this , map_) , __base) ) , )
            }));
            let __end1: Value<
                std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_,
            > = Rc::new(RefCell::new({
                std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , map_) , __base) ) , )
            }));
            'loop_: while {
                operator_ne_60(
                    LvalueRef::bind(__begin1.as_pointer()),
                    LvalueRef::bind(__end1.as_pointer()),
                )
            } {
                'for_body: {
                    let __decomp_62 : Ptr< (Value<Pool_Key>, Value<Pool_Mode>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).const_cast() ;
                    let k: Ptr<Pool_Key> = {
                        (*__decomp_62.upgrade().deref())
                            .get_value::<0>()
                            .as_pointer()
                    };
                    let m: Ptr<Pool_Mode> = {
                        (*__decomp_62.upgrade().deref())
                            .get_value::<1>()
                            .as_pointer()
                    };
                    s += { (*k.upgrade().deref()).k } * ((m.read()) as i32);
                }
                std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
            }
        }
        {
            let __begin1: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
                Rc::new(RefCell::new({
                    std_list_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(
                        field_ptr!(this, list_),
                    ))
                }));
            let __end1: Value<std___cpp2rust_list_iterator_Pool_Item__true_> =
                Rc::new(RefCell::new({
                    std_list_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(
                        field_ptr!(this, list_),
                    ))
                }));
            'loop_: while {
                operator_ne_51(
                    LvalueRef::bind(__begin1.as_pointer()),
                    LvalueRef::bind(__end1.as_pointer()),
                )
            } {
                'for_body: {
                    let l: Ptr<Pool_Item> = ({
                        std___cpp2rust_list_iterator_Pool_Item__true_::operator_deref(
                            LvalueRef::bind(__begin1.as_pointer()),
                        )
                    })
                    .const_cast();
                    s += field!(l, i).read();
                }
                std___cpp2rust_list_iterator_Pool_Item__true_::operator_inc_6(LvalueRef::bind(
                    __begin1.as_pointer(),
                ));
            }
        }
        {
            let it : Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ > = Rc::new(RefCell::new(  { vector_crbegin_63 ( LvalueRef ::bind ( field_ptr!(this , vector_) ) , ) }   )) ;
            'loop_: while {
                temporary!(__tmp_27: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_27 = Rc::new(RefCell::new({
                            vector_crend_64(LvalueRef::bind(field_ptr!(this, vector_)))
                        }))
                    );
                    operator_ne_2(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_27.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    s += field!(  { std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   , i).read() ;
                }
                std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ :: operator_inc_8 ( LvalueRef::bind(it .as_pointer() ) , ) ;
            }
        }
        return s + field!(
            ({
                std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::front_12(
                    LvalueRef::bind(field_ptr!(this, queue_)),
                )
            })
            .const_cast(),
            i
        )
        .read();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Pool>>) {
        let _a0 = _a0.const_cast();
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_7(
            field_ptr!(this, items_),
            LvalueRef::bind(field_ptr!(_a0, items_)),
        );
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::constructor_7(
            field_ptr!(this, writers_),
            LvalueRef::bind(field_ptr!(_a0, writers_)),
        );
        std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__::constructor_3(
            field_ptr!(this, set_),
            LvalueRef::bind(field_ptr!(_a0, set_)),
        );
        std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_3(field_ptr!(this, map_), LvalueRef::bind(field_ptr!(_a0 , map_) )) ;
        std_list_Pool_Item__std_allocator_Pool_Item__::constructor_7(
            field_ptr!(this, list_),
            LvalueRef::bind(field_ptr!(_a0, list_)),
        );
        CxxVector::construct(
            field_ptr!(this, vector_),
            ((field_ptr!(_a0, vector_)).bind_lvalue_const(),),
        );
        std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::constructor_10(
            field_ptr!(this, queue_),
            LvalueRef::bind(field_ptr!(_a0, queue_)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Pool>) {
        let _a0 = _a0.as_pointer();
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_9(
            field_ptr!(this, items_),
            RvalueRef::bind(field_ptr!(_a0, items_)),
        );
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::constructor_9(
            field_ptr!(this, writers_),
            RvalueRef::bind(field_ptr!(_a0, writers_)),
        );
        std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__::constructor_4(
            field_ptr!(this, set_),
            RvalueRef::bind(field_ptr!(_a0, set_)),
        );
        std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_4(field_ptr!(this, map_), RvalueRef::bind(field_ptr!(_a0 , map_) )) ;
        std_list_Pool_Item__std_allocator_Pool_Item__::constructor_9(
            field_ptr!(this, list_),
            RvalueRef::bind(field_ptr!(_a0, list_)),
        );
        CxxVector::construct(
            field_ptr!(this, vector_),
            ((field_ptr!(_a0, vector_)).bind_rvalue(),),
        );
        std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::constructor_11(
            field_ptr!(this, queue_),
            RvalueRef::bind(field_ptr!(_a0, queue_)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_1(field_ptr!(this, items_));
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::constructor_1(field_ptr!(
            this, writers_
        ));
        std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__::constructor_1(field_ptr!(
            this, set_
        ));
        std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_1(field_ptr!(this, map_)) ;
        std_list_Pool_Item__std_allocator_Pool_Item__::constructor_1(field_ptr!(this, list_));
        CxxVector::construct(field_ptr!(this, vector_), ());
        std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::constructor_1(
            field_ptr!(this, queue_),
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, Pool::constructor_1());
    {
        Pool::add(LvalueRef::bind(p.as_pointer()), 3)
    };
    {
        Pool::add(LvalueRef::bind(p.as_pointer()), 4)
    };
    printf!(b"%d\n", { Pool::sum(LvalueRef::bind(p.as_pointer()),) });
    0
}
pub fn allocator_allocate_65(
    self_: LvalueRef<CxxAllocator<Pool_Item>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Pool_Item> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Pool_Item> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_66(_a0: LvalueRef<Const<CxxAllocator<Pool_Item>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_67(
    _a0: LvalueRef<CxxAllocator<Pool_Item>>,
    mut object: Ptr<Pool_Item>,
    args: RvalueRef<Pool_Item>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Pool_Item>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_68(
    _a0: LvalueRef<CxxAllocator<Pool_Item>>,
    mut object: Ptr<Pool_Item>,
    args: LvalueRef<Const<Pool_Item>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Pool_Item>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_destroy_69(_a0: LvalueRef<CxxAllocator<Pool_Item>>, mut object: Ptr<Pool_Item>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_70(
    _a0: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    _a1: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}pub fn vector_crbegin_63 ( self_: LvalueRef<Const<CxxVector<Pool_Item> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____{
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_28: Value<RandomAccessIterator<Pool_Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn vector_crend_64 ( self_: LvalueRef<Const<CxxVector<Pool_Item> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____{
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_29: Value<RandomAccessIterator<Pool_Item> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( *self_.upgrade().deref()  ).begin() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
impl Swappable for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type IndirectionResult = LvalueRef<Const<Pool_Key>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Key>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    type IndirectionResult = LvalueRef<(Value<Pool_Key>, Value<Pool_Mode>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Pool_Key>, Value<Pool_Mode>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_list_iterator_Pool_Item__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type IndirectionResult = LvalueRef<Const<Pool_Item>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pool_Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pool_Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pool_Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pool_Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
