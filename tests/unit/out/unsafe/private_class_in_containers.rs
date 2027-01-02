#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__false__ {
    base_: std___cpp2rust_deque_iterator_Pool_Item__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__false__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *mut Pool_Item;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
    base_: std___cpp2rust_deque_iterator_Pool_Item__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_deque_iterator_Pool_Item__true_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__;
        return (*this).base_;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const Pool_Item {
        let this = this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__;
        let mut position: std___cpp2rust_deque_iterator_Pool_Item__true_ = (*this).base_;
        std___cpp2rust_deque_iterator_Pool_Item__true_::operator_dec_9(LvalueRef::bind(
            &raw mut position,
        ));
        {
            return (std___cpp2rust_deque_iterator_Pool_Item__true_::operator_deref(
                LvalueRef::bind(&raw const position),
            ))
            .as_ptr() as *const Pool_Item;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__> {
        let this = this.as_ptr()
            as *mut std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__;
        std___cpp2rust_deque_iterator_Pool_Item__true_::operator_dec_9(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *const Pool_Item;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__false__ {
    base_: std___cpp2rust_deque_iterator_Pool_Item_ptr__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__false__ {
    type DifferenceType = isize;
    type ValueType = *mut Pool_Item;
    type Pointer = *mut *mut Pool_Item;
    type Reference = LvalueRef<*mut Pool_Item>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__true__ {
    base_: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item_ptr__true__ {
    type DifferenceType = isize;
    type ValueType = *mut Pool_Item;
    type Pointer = *const *mut Pool_Item;
    type Reference = LvalueRef<Const<*mut Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_Pool_Key__true__ {
    base_: std___cpp2rust_tree_iterator_Pool_Key__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_Pool_Key__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_Pool_Key__true__ {
    type DifferenceType = isize;
    type ValueType = Pool_Key;
    type Pointer = *const Pool_Key;
    type Reference = LvalueRef<Const<Pool_Key>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false__ { type DifferenceType = isize ; type ValueType = (Pool_Key, Pool_Mode) ; type Pointer = *mut (Pool_Key, Pool_Mode) ; type Reference = LvalueRef<(Pool_Key, Pool_Mode) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true__ { type DifferenceType = isize ; type ValueType = (Pool_Key, Pool_Mode) ; type Pointer = *const (Pool_Key, Pool_Mode) ; type Reference = LvalueRef<Const<(Pool_Key, Pool_Mode) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__false__ {
    base_: std___cpp2rust_list_iterator_Pool_Item__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__false__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *mut Pool_Item;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__true__ {
    base_: std___cpp2rust_list_iterator_Pool_Item__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Pool_Item__true__ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *const Pool_Item;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____
{
    base_: RandomAccessIterator<Pool_Item>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<Pool_Item> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<Pool_Item>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Pool_Item> , ) { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const Pool_Item { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  ; object!(position,  RandomAccessIterator<Pool_Item>  , |position| Constructor::construct( position , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
{ return   (Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *const Pool_Item     ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  ; PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ { type DifferenceType = isize ; type ValueType = Pool_Item ; type Pointer = *const Pool_Item ; type Reference = LvalueRef<Const<Pool_Item >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__>>,
) -> bool {
    let a =
        a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__;
    let b =
        b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__;
    return {
        temporary!(__tmp_0: std___cpp2rust_deque_iterator_Pool_Item__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_deque_iterator_Pool_Item__true_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_0 =
                    std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::base(
                        LvalueRef::bind(&raw const (*a)),
                    )
            );
            temporary!(
                __tmp_1 =
                    std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::base(
                        LvalueRef::bind(&raw const (*b)),
                    )
            );
            operator_ne_1(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        }
    };
}
pub unsafe fn operator_ne_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<Pool_Item> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<Pool_Item> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<i32>,
) -> *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut Pool_Item = Box::leak(Box::new(<Pool_Item>::zero_init()));
            Pool_Item::constructor_1(__p, *args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    args: RvalueRef<*mut Pool_Item>,
) -> *mut *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    let args = args.as_ptr() as *mut *mut Pool_Item;
    {
        return Box::leak(Box::new(*args)) as *mut *mut Pool_Item;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    args: RvalueRef<Pool_Key>,
) -> *mut std___cpp2rust_tree_node_Pool_Key_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Key>;
    let args = args.as_ptr() as *mut Pool_Key;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_Pool_Key_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_Pool_Key_>::zero_init()));
            std___cpp2rust_tree_node_Pool_Key_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Pool_Key>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Pool_Key;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: RvalueRef<Pool_Item>,
) -> *mut std___cpp2rust_list_node_Pool_Item_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *mut Pool_Item;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_Pool_Item_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_Pool_Item_>::zero_init()));
            std___cpp2rust_list_node_Pool_Item_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: RvalueRef<Pool_Item>,
) -> *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *mut Pool_Item;
    {
        return Box::leak(Box::new(*args)) as *mut Pool_Item;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
    args: LvalueRef<Const<(Pool_Key, Pool_Mode)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    let args = args.as_ptr() as *const (Pool_Key, Pool_Mode);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
    args: RvalueRef<(Pool_Key, Pool_Mode)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    let args = args.as_ptr() as *mut (Pool_Key, Pool_Mode);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<Const<Pool_Item>>,
) -> *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *const Pool_Item;
    {
        return Box::leak(Box::new(*args)) as *mut Pool_Item;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    args: LvalueRef<Const<Pool_Key>>,
) -> *mut std___cpp2rust_tree_node_Pool_Key_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Key>;
    let args = args.as_ptr() as *const Pool_Key;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_Pool_Key_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_Pool_Key_>::zero_init()));
            std___cpp2rust_tree_node_Pool_Key_::constructor_1_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    args: LvalueRef<Const<*mut Pool_Item>>,
) -> *mut *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    let args = args.as_ptr() as *const *mut Pool_Item;
    {
        return Box::leak(Box::new(*args)) as *mut *mut Pool_Item;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<Const<Pool_Item>>,
) -> *mut std___cpp2rust_list_node_Pool_Item_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *const Pool_Item;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_Pool_Item_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_Pool_Item_>::zero_init()));
            std___cpp2rust_list_node_Pool_Item_::constructor_1_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_15(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<i32>,
) -> *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *mut i32;
    {
        return __cpp2rust_new_node_3(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_16(
    allocator: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    args: RvalueRef<*mut Pool_Item>,
) -> *mut *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    let args = args.as_ptr() as *mut *mut Pool_Item;
    {
        return __cpp2rust_new_node_4(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_17(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: RvalueRef<Pool_Item>,
) -> *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *mut Pool_Item;
    {
        return __cpp2rust_new_node_8(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_18(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    args: LvalueRef<Const<Pool_Item>>,
) -> *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *const Pool_Item;
    {
        return __cpp2rust_new_node_11(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    args: LvalueRef<Const<*mut Pool_Item>>,
) -> *mut *mut Pool_Item {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    let args = args.as_ptr() as *const *mut Pool_Item;
    {
        return __cpp2rust_new_node_13(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_20(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    mut object: *mut Pool_Item,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    mut object: *mut *mut Pool_Item,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    mut object: *mut std___cpp2rust_tree_node_Pool_Key_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Key>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    mut object: *mut std___cpp2rust_list_node_Pool_Item_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_25(
    __return: *mut CxxAllocator<(Pool_Key, Pool_Mode)>,
    allocator: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_26(
    __return: *mut CxxAllocator<Pool_Item>,
    allocator: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Item>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_27(
    __return: *mut CxxAllocator<Pool_Key>,
    allocator: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pool_Key>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_28(
    __return: *mut CxxAllocator<*mut Pool_Item>,
    allocator: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_29(
    a: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
    b: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    let b = b.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_30(
    a: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Pool_Item>;
    let b = b.as_ptr() as *const CxxAllocator<Pool_Item>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_31(
    a: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Pool_Key>;
    let b = b.as_ptr() as *const CxxAllocator<Pool_Key>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_32(
    a: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    let b = b.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_33(
    a: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
    b: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    let b = b.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_34(
    a: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Pool_Item>;
    let b = b.as_ptr() as *const CxxAllocator<Pool_Item>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_35(
    a: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Pool_Key>;
    let b = b.as_ptr() as *const CxxAllocator<Pool_Key>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_36(
    a: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    let b = b.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_37(
    allocator: LvalueRef<CxxAllocator<(Pool_Key, Pool_Mode)>>,
    other: LvalueRef<CxxAllocator<(Pool_Key, Pool_Mode)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Pool_Key, Pool_Mode)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Pool_Key, Pool_Mode)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_38(
    allocator: LvalueRef<CxxAllocator<Pool_Item>>,
    other: LvalueRef<CxxAllocator<Pool_Item>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Pool_Item>;
    let other = other.as_ptr() as *mut CxxAllocator<Pool_Item>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_39(
    allocator: LvalueRef<CxxAllocator<Pool_Key>>,
    other: LvalueRef<CxxAllocator<Pool_Key>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Pool_Key>;
    let other = other.as_ptr() as *mut CxxAllocator<Pool_Key>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_40(
    allocator: LvalueRef<CxxAllocator<*mut Pool_Item>>,
    other: LvalueRef<CxxAllocator<*mut Pool_Item>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<*mut Pool_Item>;
    let other = other.as_ptr() as *mut CxxAllocator<*mut Pool_Item>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_41(
    a: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Pool_Item>;
    let b = b.as_ptr() as *const CxxAllocator<Pool_Item>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_42(
    a: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
    b: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    let b = b.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_43(
    allocator: LvalueRef<CxxAllocator<(Pool_Key, Pool_Mode)>>,
    other: LvalueRef<Const<CxxAllocator<(Pool_Key, Pool_Mode)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Pool_Key, Pool_Mode)>;
    let other = other.as_ptr() as *const CxxAllocator<(Pool_Key, Pool_Mode)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_44(
    allocator: LvalueRef<CxxAllocator<Pool_Item>>,
    other: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Pool_Item>;
    let other = other.as_ptr() as *const CxxAllocator<Pool_Item>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_45(
    allocator: LvalueRef<CxxAllocator<Pool_Key>>,
    other: LvalueRef<Const<CxxAllocator<Pool_Key>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Pool_Key>;
    let other = other.as_ptr() as *const CxxAllocator<Pool_Key>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_46(
    allocator: LvalueRef<CxxAllocator<*mut Pool_Item>>,
    other: LvalueRef<Const<CxxAllocator<*mut Pool_Item>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<*mut Pool_Item>;
    let other = other.as_ptr() as *const CxxAllocator<*mut Pool_Item>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_Pool_Key_ {
    __empty: EmptyObject,
}
impl std_less_Pool_Key_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Pool_Key>>,
        b: LvalueRef<Const<Pool_Key>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_Pool_Key_;
        let a = a.as_ptr() as *const Pool_Key;
        let b = b.as_ptr() as *const Pool_Key;
        return Pool_Key::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_Pool_Key_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_Pool_Key_ {
    pub unsafe fn key(value: LvalueRef<Const<Pool_Key>>) -> LvalueRef<Const<Pool_Key>> {
        let value = value.as_ptr() as *const Pool_Key;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Pool_Key, Pool_Mode)>>,
    ) -> LvalueRef<Const<Pool_Key>> {
        let value = value.as_ptr() as *const (Pool_Key, Pool_Mode);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__
{
    pub __node_: *mut std___cpp2rust_tree_node_Pool_Key_,
    pub __allocator_: *mut CxxAllocator<Pool_Key>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__  ; let mut node : *mut std___cpp2rust_tree_node_Pool_Key_ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<Pool_Key> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<Pool_Key>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_Pool_Key_  = ( * this ) . __node_ ; __cpp2rust_delete_22 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
    pub __allocator_: *mut CxxAllocator<(Pool_Key, Pool_Mode)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Pool_Key, Pool_Mode)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Pool_Key, Pool_Mode)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__  = ( * this ) . __node_ ; __cpp2rust_delete_23 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { pub position : std___cpp2rust_tree_iterator_Pool_Key__true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_Pool_Key__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key___ { position : <std___cpp2rust_tree_iterator_Pool_Key__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_Pool_Key___Pool_Key__std_allocator_Pool_Key__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode____ { position : <std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode____std_pair_const_Pool_Key__Pool_Mode___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Pool_Item__false_ {
    pub __slots_: *mut *mut Pool_Item,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item__false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut Pool_Item,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Pool_Item> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_Pool_Item__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item__false_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *mut Pool_Item;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Pool_Item__true_ {
    pub __slots_: *mut *mut Pool_Item,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut Pool_Item,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_Pool_Item__true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_dec_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_Pool_Item__true_;
        (*this).__position_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item__true_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *const Pool_Item;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
    pub __slots_: *mut *mut *mut Pool_Item,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut *mut Pool_Item,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<*mut Pool_Item> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item_ptr__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_Pool_Item_ptr__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
    type DifferenceType = isize;
    type ValueType = *mut Pool_Item;
    type Pointer = *mut *mut Pool_Item;
    type Reference = LvalueRef<*mut Pool_Item>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
    pub __slots_: *mut *mut *mut Pool_Item,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut *mut Pool_Item,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<*mut Pool_Item>> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item_ptr__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_Pool_Item_ptr__true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
    type DifferenceType = isize;
    type ValueType = *mut Pool_Item;
    type Pointer = *const *mut Pool_Item;
    type Reference = LvalueRef<Const<*mut Pool_Item>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item__true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_47(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item_ptr__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item_ptr__true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_48(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item__false_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_49(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_Pool_Item_ptr__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item_ptr__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_Pool_Item_ptr__false_;
    return ((*a).__position_) != ((*b).__position_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_Pool_Item__std_allocator_Pool_Item__ {
    slots_: *mut *mut Pool_Item,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Pool_Item>,
}
impl std_deque_Pool_Item__std_allocator_Pool_Item__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_Pool_Item__std_allocator_Pool_Item__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_26(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_Pool_Item__true_ =
                std_deque_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(
                    &raw const (*other),
                ));
            let _last: std___cpp2rust_deque_iterator_Pool_Item__true_ =
                std_deque_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(
                    &raw const (*other),
                ));
            std_deque_Pool_Item__std_allocator_Pool_Item__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let other = other.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        return std_deque_Pool_Item__std_allocator_Pool_Item__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return std_deque_Pool_Item__std_allocator_Pool_Item__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        return {
            let _index: usize = (*this).size_;
            std_deque_Pool_Item__std_allocator_Pool_Item__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return {
            let _index: usize = (*this).size_;
            std_deque_Pool_Item__std_allocator_Pool_Item__::__const_iterator(
                LvalueRef::bind(this),
                _index,
            )
        };
    }
    pub unsafe fn rbegin_26(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::constructor_2(
                &raw mut __v,
                std_deque_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn rend_29(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__::constructor_2(
                &raw mut __v,
                std_deque_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Pool_Item> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn operator_index_38(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<Pool_Item>> {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return LvalueRef::bind(
            &(*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_42(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return LvalueRef::bind(
            &(*((std_deque_Pool_Item__std_allocator_Pool_Item__::operator_index_38(
                LvalueRef::bind(&raw const (*this)),
                0_usize,
            ))
            .as_ptr() as *const Pool_Item)),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<Pool_Item> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_Pool_Item__std_allocator_Pool_Item__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut Pool_Item)),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Pool_Item>>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let value = value.as_ptr() as *const Pool_Item;
        {
            let __object = this;
            let _value: *mut Pool_Item =
                std_deque_Pool_Item__std_allocator_Pool_Item__::__new_63_const_struct_Pool_Item_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(value),
                );
            std_deque_Pool_Item__std_allocator_Pool_Item__::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<Pool_Item>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let value = value.as_ptr() as *mut Pool_Item;
        {
            let __object = this;
            let _value: *mut Pool_Item =
                std_deque_Pool_Item__std_allocator_Pool_Item__::__new_63_struct_Pool_Item(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                );
            std_deque_Pool_Item__std_allocator_Pool_Item__::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        (*this).size_.prefix_dec();
        {
            let _value: *mut Pool_Item = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_Pool_Item__std_allocator_Pool_Item__::__delete(LvalueRef::bind(this), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        {
            let _value: *mut Pool_Item = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_Pool_Item__std_allocator_Pool_Item__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_Pool_Item__std_allocator_Pool_Item__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut Pool_Item) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        __cpp2rust_delete_20(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let other = other.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let other = other.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        if {
            let _a: *const CxxAllocator<Pool_Item> = &(*this).allocator_;
            let _b: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
            __cpp2rust_same_allocator_30(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_Pool_Item__std_allocator_Pool_Item__::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position: std___cpp2rust_deque_iterator_Pool_Item__false_ =
                    std_deque_Pool_Item__std_allocator_Pool_Item__::begin_19(LvalueRef::bind(
                        &raw mut (*other),
                    ));
                'loop_: while {
                    temporary!(__tmp_4: std___cpp2rust_deque_iterator_Pool_Item__false_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_deque_iterator_Pool_Item__false_ = &position;
                        temporary!(
                            __tmp_4 = std_deque_Pool_Item__std_allocator_Pool_Item__::end_22(
                                LvalueRef::bind(&raw mut (*other)),
                            )
                        );
                        operator_ne_48(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
                    }
                } {
                    'for_body: {
                        std_deque_Pool_Item__std_allocator_Pool_Item__::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_Pool_Item__false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Pool_Item ) ) ) , ) ;
                    }
                    std___cpp2rust_deque_iterator_Pool_Item__false_::operator_inc_7(
                        LvalueRef::bind(&raw mut position),
                    );
                }
            }
            std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(
                &raw mut (*other),
            ));
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_Pool_Item__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_Pool_Item__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item__true_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_Pool_Item__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_Pool_Item__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut Pool_Item = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut Pool_Item]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Pool_Item>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut Pool_Item) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        std_deque_Pool_Item__std_allocator_Pool_Item__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_Pool_Item__true_,
        mut last: std___cpp2rust_deque_iterator_Pool_Item__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_Pool_Item__true_ = &first;
                operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            (*((std_deque_Pool_Item__std_allocator_Pool_Item__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut Pool_Item)) =
                *((std___cpp2rust_deque_iterator_Pool_Item__true_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *const Pool_Item);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_Pool_Item__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_Pool_Item__std_allocator_Pool_Item__::pop_back(LvalueRef::bind(this));
        }
        std_deque_Pool_Item__std_allocator_Pool_Item__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    pub unsafe fn emplace_back_47_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<i32>,
    ) -> LvalueRef<Pool_Item> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let args = args.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut Pool_Item =
                std_deque_Pool_Item__std_allocator_Pool_Item__::__new_63_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(args),
                );
            std_deque_Pool_Item__std_allocator_Pool_Item__::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
        return LvalueRef::bind(
            (std_deque_Pool_Item__std_allocator_Pool_Item__::back_43(LvalueRef::bind(this)))
                .as_ptr() as *mut Pool_Item,
        );
    }
    unsafe fn __new_63_int_ref(this: LvalueRef<Self>, args: LvalueRef<i32>) -> *mut Pool_Item {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_element_15(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_struct_Pool_Item(
        this: LvalueRef<Self>,
        args: RvalueRef<Pool_Item>,
    ) -> *mut Pool_Item {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let args = args.as_ptr() as *mut Pool_Item;
        return __cpp2rust_new_element_17(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_const_struct_Pool_Item_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Pool_Item>>,
    ) -> *mut Pool_Item {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let args = args.as_ptr() as *const Pool_Item;
        return __cpp2rust_new_element_18(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_Pool_Item__true_,
        mut last: std___cpp2rust_deque_iterator_Pool_Item__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_Pool_Item__true_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_Pool_Item__std_allocator_Pool_Item__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_Pool_Item__true_::operator_deref(
                        LvalueRef::bind(&raw const first),
                    ))
                    .as_ptr() as *const Pool_Item)),
                ),
            );
            std___cpp2rust_deque_iterator_Pool_Item__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_Pool_Item__std_allocator_Pool_Item__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Pool_Item>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_Pool_Item__std_allocator_Pool_Item__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_Pool_Item__std_allocator_Pool_Item__>>,
    ) -> LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let other = other.as_ptr() as *const std_deque_Pool_Item__std_allocator_Pool_Item__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<Pool_Item> = &(*this).allocator_;
                let _b: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_41(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<Pool_Item> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
                __cpp2rust_copy_allocator_44(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_Pool_Item__true_ =
                    std_deque_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_deque_iterator_Pool_Item__true_ =
                    std_deque_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_deque_Pool_Item__std_allocator_Pool_Item__::assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_Pool_Item__std_allocator_Pool_Item__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__>,
    ) -> LvalueRef<std_deque_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        let other = other.as_ptr() as *mut std_deque_Pool_Item__std_allocator_Pool_Item__;
        if (this) != (other) {
            std_deque_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<Pool_Item> = &(*this).allocator_;
                let _b: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
                __cpp2rust_takes_memory_34(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<Pool_Item> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<Pool_Item> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_38(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_Pool_Item__std_allocator_Pool_Item__::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_Pool_Item__std_allocator_Pool_Item__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    slots_: *mut *mut *mut Pool_Item,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<*mut Pool_Item>,
}
impl std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_28(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ =
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_20(LvalueRef::bind(
                    &raw const (*other),
                ));
            let _last: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ =
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_23(LvalueRef::bind(
                    &raw const (*other),
                ));
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) {
        let other = other.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        return std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        return std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        return {
            let _index: usize = (*this).size_;
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        return {
            let _index: usize = (*this).size_;
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__const_iterator(
                LvalueRef::bind(this),
                _index,
            )
        };
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<*mut Pool_Item> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<*mut Pool_Item>>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let value = value.as_ptr() as *const *mut Pool_Item;
        {
            let __object = this;
            let _value: *mut *mut Pool_Item  = std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__new_63_struct_Pool_Item_ptrconst_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<*mut Pool_Item>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let value = value.as_ptr() as *mut *mut Pool_Item;
        {
            let __object = this;
            let _value: *mut *mut Pool_Item  = std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__new_63_struct_Pool_Item_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        (*this).size_.prefix_dec();
        {
            let _value: *mut *mut Pool_Item = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        {
            let _value: *mut *mut Pool_Item = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::pop_front(LvalueRef::bind(
                this,
            ));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut *mut Pool_Item) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        __cpp2rust_delete_21(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let other = other.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let other = other.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        if {
            let _a: *const CxxAllocator<*mut Pool_Item> = &(*this).allocator_;
            let _b: *const CxxAllocator<*mut Pool_Item> = &(*other).allocator_;
            __cpp2rust_same_allocator_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position: std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ =
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_19(
                        LvalueRef::bind(&raw mut (*other)),
                    );
                'loop_: while {
                    temporary!(__tmp_5: std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ =
                            &position;
                        temporary!(
                            __tmp_5 =
                                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_22(
                                    LvalueRef::bind(&raw mut (*other)),
                                )
                        );
                        operator_ne_49(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
                    }
                } {
                    'for_body: {
                        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut *mut Pool_Item ) ) ) , ) ;
                    }
                    std___cpp2rust_deque_iterator_Pool_Item_ptr__false_::operator_inc_7(
                        LvalueRef::bind(&raw mut position),
                    );
                }
            }
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(
                &raw mut (*other),
            ));
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_Pool_Item_ptr__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_Pool_Item_ptr__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ {
        let this = this.as_ptr() as *const std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut *mut Pool_Item = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut *mut Pool_Item]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut *mut Pool_Item>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut *mut Pool_Item) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__reserve_one(LvalueRef::bind(
            this,
        ));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
        mut last: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ = &first;
                operator_ne_47(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            (*((std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut *mut Pool_Item)) =
                *((std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_deref(
                    LvalueRef::bind(&raw const first),
                ))
                .as_ptr() as *const *mut Pool_Item);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::pop_back(LvalueRef::bind(this));
        }
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    unsafe fn __new_63_struct_Pool_Item_ptr(
        this: LvalueRef<Self>,
        args: RvalueRef<*mut Pool_Item>,
    ) -> *mut *mut Pool_Item {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let args = args.as_ptr() as *mut *mut Pool_Item;
        return __cpp2rust_new_element_16(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_struct_Pool_Item_ptrconst_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<*mut Pool_Item>>,
    ) -> *mut *mut Pool_Item {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let args = args.as_ptr() as *const *mut Pool_Item;
        return __cpp2rust_new_element_19(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
        mut last: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ = &first;
            operator_ne_47(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_deref(
                        LvalueRef::bind(&raw const first),
                    ))
                    .as_ptr() as *const *mut Pool_Item)),
                ),
            );
            std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut *mut Pool_Item>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>>,
    ) -> LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let other = other.as_ptr() as *const std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<*mut Pool_Item> = &(*this).allocator_;
                let _b: *const CxxAllocator<*mut Pool_Item> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_42(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(
                    this,
                ));
            }
            ({
                let _allocator: *mut CxxAllocator<*mut Pool_Item> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<*mut Pool_Item> = &(*other).allocator_;
                __cpp2rust_copy_allocator_46(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ =
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_20(
                        LvalueRef::bind(&raw const (*other)),
                    );
                let _last: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ =
                    std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_23(
                        LvalueRef::bind(&raw const (*other)),
                    );
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::assign_15_class_std___cpp2rust_deque_iterator_struct_Pool_Item_ptr__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__>,
    ) -> LvalueRef<std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__> {
        let this = this.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        let other = other.as_ptr() as *mut std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__;
        if (this) != (other) {
            std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<*mut Pool_Item> = &(*this).allocator_;
                let _b: *const CxxAllocator<*mut Pool_Item> = &(*other).allocator_;
                __cpp2rust_takes_memory_36(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<*mut Pool_Item> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<*mut Pool_Item> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_40(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_Pool_Item_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<Pool_Item>) {
        let args = args.as_ptr() as *mut Pool_Item;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_list_node_Pool_Item_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<Pool_Item>>) {
        let args = args.as_ptr() as *const Pool_Item;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_Pool_Item_ {
    pub __base: std___cpp2rust_list_link,
    pub value: Pool_Item,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_Pool_Item__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_Pool_Item__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Pool_Item> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_Pool_Item_, __base)
                as *mut std___cpp2rust_list_node_Pool_Item_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Pool_Item__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_Pool_Item__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_Pool_Item__false_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *mut Pool_Item;
    type Reference = LvalueRef<Pool_Item>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_Pool_Item__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_Pool_Item__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_Pool_Item__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_Pool_Item_, __base)
                as *mut std___cpp2rust_list_node_Pool_Item_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Pool_Item__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_Pool_Item__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_Pool_Item__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_Pool_Item__true_;
        let mut old: std___cpp2rust_list_iterator_Pool_Item__true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type DifferenceType = isize;
    type ValueType = Pool_Item;
    type Pointer = *const Pool_Item;
    type Reference = LvalueRef<Const<Pool_Item>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_50(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_51(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_52(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Pool_Item__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_Pool_Item__false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_Pool_Item__std_allocator_Pool_Item__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<Pool_Item>,
}
impl std_list_Pool_Item__std_allocator_Pool_Item__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_list_Pool_Item__std_allocator_Pool_Item__>>,
    ) {
        let other = other.as_ptr() as *const std_list_Pool_Item__std_allocator_Pool_Item__;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_26(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_6: std___cpp2rust_list_iterator_Pool_Item__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_Pool_Item__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_Pool_Item__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_6 = std_list_Pool_Item__std_allocator_Pool_Item__::end_22(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_list_iterator_Pool_Item__true_ =
                    std_list_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_Pool_Item__true_ =
                    std_list_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_list_Pool_Item__std_allocator_Pool_Item__::insert_52_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let other = other.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).end_ = Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link;
        std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind(&raw mut (*other)));
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_Pool_Item__true_ {
        let this = this.as_ptr() as *const std_list_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__true_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_Pool_Item__true_ {
        let this = this.as_ptr() as *const std_list_Pool_Item__std_allocator_Pool_Item__;
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__true_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<Pool_Item>) {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let value = value.as_ptr() as *mut Pool_Item;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_Pool_Item__std_allocator_Pool_Item__::__new_75_struct_Pool_Item(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_Pool_Item__std_allocator_Pool_Item__::__link(
                LvalueRef::bind(__object),
                _next,
                _link,
            )
        };
    }
    pub unsafe fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let mut next: *mut std___cpp2rust_list_link = (*position.__link_).next;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_list_node_Pool_Item_ =
                std_list_Pool_Item__std_allocator_Pool_Item__::__unlink(
                    LvalueRef::bind(this),
                    position.__link_,
                );
            std_list_Pool_Item__std_allocator_Pool_Item__::__delete(
                LvalueRef::bind(__object),
                _node,
            )
        };
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_55(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_Pool_Item__true_,
        mut last: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_Pool_Item__true_ = &first;
            operator_ne_51(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_8: std___cpp2rust_list_iterator_Pool_Item__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_7: std___cpp2rust_list_iterator_Pool_Item__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_7,
                        std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                            &raw mut __tmp_7,
                            LvalueRef::bind(temporary!(
                                __tmp_8 = std_list_Pool_Item__std_allocator_Pool_Item__::erase_54(
                                    LvalueRef::bind(this),
                                    first,
                                )
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_ptr()
            };
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                &raw mut __v,
                last.__link_,
            );
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_Pool_Item__std_allocator_Pool_Item__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_Pool_Item_, __base)
                    as *mut std___cpp2rust_list_node_Pool_Item_,
            );
            link = next;
        }
        std_list_Pool_Item__std_allocator_Pool_Item__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_Pool_Item_) {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        __cpp2rust_delete_24(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__>,
    ) {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let other = other.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        if {
            let _a: *const CxxAllocator<Pool_Item> = &(*this).allocator_;
            let _b: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
            __cpp2rust_same_allocator_30(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            swap(
                (&mut (*this).end_).bind_lvalue(),
                (&mut (*other).end_).bind_lvalue(),
            );
            swap(
                ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let mut position: std___cpp2rust_list_iterator_Pool_Item__false_ =
                std_list_Pool_Item__std_allocator_Pool_Item__::begin_19(LvalueRef::bind(
                    &raw mut (*other),
                ));
            'loop_: while {
                temporary!(__tmp_9: std___cpp2rust_list_iterator_Pool_Item__false_ = ZeroInitialization::zero_init());
                {
                    let _a: *const std___cpp2rust_list_iterator_Pool_Item__false_ = &position;
                    temporary!(
                        __tmp_9 = std_list_Pool_Item__std_allocator_Pool_Item__::end_22(
                            LvalueRef::bind(&raw mut (*other)),
                        )
                    );
                    operator_ne_52(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
                }
            } {
                'for_body: {
                    std_list_Pool_Item__std_allocator_Pool_Item__::push_back_45(
                        LvalueRef::bind(this),
                        RvalueRef::bind(
                            &mut (*((std___cpp2rust_list_iterator_Pool_Item__false_::operator_deref(
                                LvalueRef::bind(&raw const position),
                            ))
                            .as_ptr() as *mut Pool_Item)),
                        ),
                    );
                }
                std___cpp2rust_list_iterator_Pool_Item__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(&raw mut (*other)));
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_Pool_Item_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(link, std___cpp2rust_list_node_Pool_Item_, __base)
            as *mut std___cpp2rust_list_node_Pool_Item_;
    }
    pub unsafe fn assign_15_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_Pool_Item__true_,
        mut last: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let mut position: std___cpp2rust_list_iterator_Pool_Item__false_ =
            std_list_Pool_Item__std_allocator_Pool_Item__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_10: std___cpp2rust_list_iterator_Pool_Item__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_Pool_Item__false_ = &position;
                temporary!(
                    __tmp_10 = std_list_Pool_Item__std_allocator_Pool_Item__::end_22(
                        LvalueRef::bind(this),
                    )
                );
                operator_ne_52(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
            }) && ({
                let _a: *const std___cpp2rust_list_iterator_Pool_Item__true_ = &first;
                operator_ne_51(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        } {
            (*((std___cpp2rust_list_iterator_Pool_Item__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut Pool_Item)) =
                *((std___cpp2rust_list_iterator_Pool_Item__true_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *const Pool_Item);
            std___cpp2rust_list_iterator_Pool_Item__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            std___cpp2rust_list_iterator_Pool_Item__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        if {
            let _a: *const std___cpp2rust_list_iterator_Pool_Item__true_ = &first;
            operator_eq_50(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_11: std___cpp2rust_list_iterator_Pool_Item__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _last: std___cpp2rust_list_iterator_Pool_Item__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_Pool_Item__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_11 = std_list_Pool_Item__std_allocator_Pool_Item__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_Pool_Item__std_allocator_Pool_Item__::erase_55(
                        LvalueRef::bind(__object),
                        {
                            let mut __v: std___cpp2rust_list_iterator_Pool_Item__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&position),
                            );
                            __v
                        },
                        _last,
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_12: std___cpp2rust_list_iterator_Pool_Item__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _position: std___cpp2rust_list_iterator_Pool_Item__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_Pool_Item__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_Pool_Item__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_12 = std_list_Pool_Item__std_allocator_Pool_Item__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_Pool_Item__std_allocator_Pool_Item__::insert_52_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(__object) , _position , first , last , )
                }
            };
        }
    }
    pub unsafe fn insert_52_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_Pool_Item__true_,
        mut first: std___cpp2rust_list_iterator_Pool_Item__true_,
        mut last: std___cpp2rust_list_iterator_Pool_Item__true_,
    ) -> std___cpp2rust_list_iterator_Pool_Item__false_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_Pool_Item__true_ = &first;
            operator_ne_51(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_Pool_Item__std_allocator_Pool_Item__::__new_75_const_struct_Pool_Item_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_list_iterator_Pool_Item__true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Pool_Item ) ) ) , ) , __base) as *mut std___cpp2rust_list_link   ;
                std_list_Pool_Item__std_allocator_Pool_Item__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            std___cpp2rust_list_iterator_Pool_Item__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_Pool_Item__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Pool_Item__false_::constructor_2(
                &raw mut __v,
                (*before).next,
            );
            __v
        };
    }
    unsafe fn __new_75_struct_Pool_Item(
        this: LvalueRef<Self>,
        args: RvalueRef<Pool_Item>,
    ) -> *mut std___cpp2rust_list_node_Pool_Item_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let args = args.as_ptr() as *mut Pool_Item;
        return __cpp2rust_new_node_7(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_75_const_struct_Pool_Item_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Pool_Item>>,
    ) -> *mut std___cpp2rust_list_node_Pool_Item_ {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let args = args.as_ptr() as *const Pool_Item;
        return __cpp2rust_new_node_14(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_Pool_Item__std_allocator_Pool_Item__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_list_Pool_Item__std_allocator_Pool_Item__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_Pool_Item__std_allocator_Pool_Item__>>,
    ) -> LvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let other = other.as_ptr() as *const std_list_Pool_Item__std_allocator_Pool_Item__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<Pool_Item> = &(*this).allocator_;
                let _b: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_41(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<Pool_Item> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
                __cpp2rust_copy_allocator_44(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_list_iterator_Pool_Item__true_ =
                    std_list_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_Pool_Item__true_ =
                    std_list_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_list_Pool_Item__std_allocator_Pool_Item__::assign_15_class_std___cpp2rust_list_iterator_struct_Pool_Item__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_list_Pool_Item__std_allocator_Pool_Item__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__>,
    ) -> LvalueRef<std_list_Pool_Item__std_allocator_Pool_Item__> {
        let this = this.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        let other = other.as_ptr() as *mut std_list_Pool_Item__std_allocator_Pool_Item__;
        if (this) != (other) {
            std_list_Pool_Item__std_allocator_Pool_Item__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<Pool_Item> = &(*this).allocator_;
                let _b: *const CxxAllocator<Pool_Item> = &(*other).allocator_;
                __cpp2rust_takes_memory_34(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<Pool_Item> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<Pool_Item> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_38(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                swap(
                    (&mut (*this).end_).bind_lvalue(),
                    (&mut (*other).end_).bind_lvalue(),
                );
                swap(
                    ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                    ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                );
            } else {
                std_list_Pool_Item__std_allocator_Pool_Item__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_Pool_Key_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<Pool_Key>) {
        let args = args.as_ptr() as *mut Pool_Key;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_Pool_Key_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<Pool_Key>>) {
        let args = args.as_ptr() as *const Pool_Key;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_Pool_Key_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: Pool_Key,
}
impl std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Pool_Key, Pool_Mode)>>) {
        let args = args.as_ptr() as *const (Pool_Key, Pool_Mode);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Pool_Key, Pool_Mode)>) {
        let args = args.as_ptr() as *mut (Pool_Key, Pool_Mode);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Pool_Key>,
    ) {
        let key = key.as_ptr() as *mut Pool_Key;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(0_u32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Pool_Key, Pool_Mode),
}
pub unsafe fn __cpp2rust_tree_next_53(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_54(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_55(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_56(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_55(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_57(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_55(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_58(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_56(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_57(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_57(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_56(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_Pool_Key__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_Pool_Key__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Key>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_Pool_Key__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_Pool_Key_, __base)
                as *mut std___cpp2rust_tree_node_Pool_Key_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_Pool_Key__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_Pool_Key__true_;
        (*this).__link_ = __cpp2rust_tree_next_53((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_Pool_Key__true_;
        let mut old: std___cpp2rust_tree_iterator_Pool_Key__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_53((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type DifferenceType = isize;
    type ValueType = Pool_Key;
    type Pointer = *const Pool_Key;
    type Reference = LvalueRef<Const<Pool_Key>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_Pool_Key__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Pool_Key, Pool_Mode)> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Pool_Key, Pool_Mode) {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__))
            .value as *mut (Pool_Key, Pool_Mode);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_> {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_;
        (*this).__link_ = __cpp2rust_tree_next_53((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ =
            *this;
        (*this).__link_ = __cpp2rust_tree_next_53((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    type DifferenceType = isize;
    type ValueType = (Pool_Key, Pool_Mode);
    type Pointer = *mut (Pool_Key, Pool_Mode);
    type Reference = LvalueRef<(Pool_Key, Pool_Mode)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Pool_Key, Pool_Mode)>> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_> {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_;
        (*this).__link_ = __cpp2rust_tree_next_53((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ {
    type DifferenceType = isize;
    type ValueType = (Pool_Key, Pool_Mode);
    type Pointer = *const (Pool_Key, Pool_Mode);
    type Reference = LvalueRef<Const<(Pool_Key, Pool_Mode)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_59(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_Pool_Key__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_Pool_Key__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_Pool_Key__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_Pool_Key__true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_60(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_>>,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_61(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_>>,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_Pool_Key_,
    allocator_: CxxAllocator<Pool_Key>,
}
impl std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_Pool_Key_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_27 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_Pool_Key__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_Pool_Key__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_Pool_Key__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_Pool_Key__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_Pool_Key__true_, bool) , value: RvalueRef<Pool_Key >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let value =  value.as_ptr() as *mut Pool_Key  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Pool_Key   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Pool_Key   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_Pool_Key_  = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__new_77_struct_Pool_Key ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Pool_Key >>, ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let key =  key.as_ptr() as *const Pool_Key  ; return { let mut __v: std___cpp2rust_tree_iterator_Pool_Key__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__lower_bound_81_struct_Pool_Key ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_Pool_Key_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; __cpp2rust_delete_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; if   { let _a: *const CxxAllocator<Pool_Key>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Pool_Key>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_31 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_Pool_Key__true_ = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_13: std___cpp2rust_tree_iterator_Pool_Key__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_Pool_Key__true_  = & position ; temporary!(__tmp_13 = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_59 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_13 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_Pool_Key__true_  = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_Pool_Key_  = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__new_77_struct_Pool_Key ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_Pool_Key__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Pool_Key ) )  as *mut Pool_Key) ) ) , ) ; std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_Pool_Key__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Pool_Key >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_Pool_Key_, __base) as *const std___cpp2rust_tree_node_Pool_Key_ ) ) . value ) , ) ).as_ptr() as *const Pool_Key   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let key =  key.as_ptr() as *const Pool_Key  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_54 ( parent , ) ;
} return if std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_Pool_Key_ , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pool_Key   ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , ) ) ;
;
;
__cpp2rust_tree_insert_58 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_Pool_Key__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_Pool_Key__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_Pool_Key__true_, bool) , mut node : *mut std___cpp2rust_tree_node_Pool_Key_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pool_Key   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_Pool_Key__true_ = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_Pool_Key_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pool_Key   ) , ) ;
;
;
std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_Pool_Key__true_ , mut node : *mut std___cpp2rust_tree_node_Pool_Key_ , ) -> std___cpp2rust_tree_iterator_Pool_Key__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; { return { temporary!(__tmp_14: (std___cpp2rust_tree_iterator_Pool_Key__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_14, std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_14 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_Pool_Key_, __base) as *mut std___cpp2rust_tree_node_Pool_Key_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__new_77_const_struct_Pool_Key_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_Pool_Key_, __base) as *const std___cpp2rust_tree_node_Pool_Key_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_Pool_Key ( this: LvalueRef<Const<Self>> , args: RvalueRef<Pool_Key >, ) -> *mut std___cpp2rust_tree_node_Pool_Key_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let args =  args.as_ptr() as *mut Pool_Key  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_const_struct_Pool_Key_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Pool_Key >>, ) -> *mut std___cpp2rust_tree_node_Pool_Key_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let args =  args.as_ptr() as *const Pool_Key  ; return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_Pool_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let key =  key.as_ptr() as *const Pool_Key  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<Pool_Key>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Pool_Key>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_45 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ >, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<Pool_Key>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Pool_Key>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_35 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<Pool_Key>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Pool_Key>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_39 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_Pool_Key_,
    allocator_: CxxAllocator<(Pool_Key, Pool_Mode)>,
}
impl std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_Pool_Key_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_25 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Pool_Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let key =  key.as_ptr() as *const Pool_Key  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__lower_bound_81_struct_Pool_Key ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; __cpp2rust_delete_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; if   { let _a: *const CxxAllocator<(Pool_Key, Pool_Mode)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Pool_Key, Pool_Mode)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_29 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_  = & position ; temporary!(__tmp_15 = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_61 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_15 ) , ) }   } { 'for_body: { { temporary!(__tmp_16: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_16 = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__  = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__new_77_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Pool_Key, Pool_Mode) ) ) ) , ) ; std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Pool_Key >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ ) ) . value ) , ) ).as_ptr() as *const Pool_Key   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let key =  key.as_ptr() as *const Pool_Key  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_54 ( parent , ) ;
} return if std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pool_Key   ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , ) ) ;
;
;
__cpp2rust_tree_insert_58 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pool_Key   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Pool_Key__Pool_Mode_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Pool_Key   ) , ) ;
;
;
std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; { return { temporary!(__tmp_17: (std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_17, std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_17 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__new_77_const_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_struct_Pool_Key ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Pool_Key >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Pool_Key  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Pool_Key, Pool_Mode) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let args =  args.as_ptr() as *const (Pool_Key, Pool_Mode)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_Pool_Key__enum_Pool_Mode_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Pool_Key, Pool_Mode) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let args =  args.as_ptr() as *mut (Pool_Key, Pool_Mode)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_Pool_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Pool_Key >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let key =  key.as_ptr() as *const Pool_Key  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_Pool_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Pool_Key   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Pool_Key, Pool_Mode)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Pool_Key, Pool_Mode)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_43 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ >, ) -> LvalueRef<std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Pool_Key, Pool_Mode)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Pool_Key, Pool_Mode)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_33 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Pool_Key, Pool_Mode)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Pool_Key, Pool_Mode)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_37 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_Pool_Key__Pool_Mode__value_compare {
    compare_: std_less_Pool_Key_,
}
impl std_map_Pool_Key__Pool_Mode__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { pub __base : std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_ , }
impl std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Pool_Key >, ) -> LvalueRef<Pool_Mode > { let this =  this.as_ptr() as *mut std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; let key =  key.as_ptr() as *mut Pool_Key  ; return LvalueRef ::bind ( { temporary!(__tmp_18: (std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_18, std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_18 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_, bool) , key: RvalueRef<Pool_Key >, ) { let this =  this.as_ptr() as *mut std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; let key =  key.as_ptr() as *mut Pool_Key  ; std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::__try_emplace_18_struct_Pool_Key ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_struct_Pool_Key ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_, bool) , key: RvalueRef<Pool_Key >, ) { let this =  this.as_ptr() as *mut std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___  ; let key =  key.as_ptr() as *mut Pool_Key  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_19: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_Pool_Key__Pool_Mode__  =   { temporary!(__tmp_19 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__new_77_struct_std___cpp2rust_mapped_struct_Pool_Key ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_19 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___ {
    c: std_deque_Pool_Item__std_allocator_Pool_Item__,
}
impl std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_1(&raw mut (*this).c);
    }
    pub unsafe fn front_12(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let this = this.as_ptr()
            as *const std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___;
        return LvalueRef::bind(
            (std_deque_Pool_Item__std_allocator_Pool_Item__::front_42(LvalueRef::bind(
                &raw const (*this).c,
            )))
            .as_ptr() as *const Pool_Item,
        );
    }
    pub unsafe fn push_16(this: LvalueRef<Self>, value: RvalueRef<Pool_Item>) {
        let this = this.as_ptr()
            as *mut std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___;
        let value = value.as_ptr() as *mut Pool_Item;
        std_deque_Pool_Item__std_allocator_Pool_Item__::push_back_46(
            LvalueRef::bind(&raw mut (*this).c),
            RvalueRef::bind(value),
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        _a0: LvalueRef<Const<std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___;
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_7(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___;
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_9(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__ { pub __base : std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_ , }
impl std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__;
        std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__;
        std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
pub type Pool_Mode = u32;
pub const Pool_Mode_kSmall: Pool_Mode = 0;
pub const Pool_Mode_kBig: Pool_Mode = 1;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Pool_Item {
    pub i: i32,
}
impl Pool_Item {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).i).write(i);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pool_Key {
    pub k: i32,
}
impl Pool_Key {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Pool_Key>>) -> bool {
        let this = this.as_ptr() as *const Pool_Key;
        let o = o.as_ptr() as *const Pool_Key;
        return ((*this).k) < ((*o).k);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Pool { items_ : std_deque_Pool_Item__std_allocator_Pool_Item__ , writers_ : std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__ , set_ : std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__ , map_ : std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ , list_ : std_list_Pool_Item__std_allocator_Pool_Item__ , vector_ : CxxVector<Pool_Item> , queue_ : std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___ , }
impl Pool {
    pub unsafe fn add(this: LvalueRef<Self>, mut i: i32) {
        let this = this.as_ptr() as *mut Pool;
        std_deque_Pool_Item__std_allocator_Pool_Item__::emplace_back_47_int_ref(
            LvalueRef::bind(&raw mut (*this).items_),
            LvalueRef::bind(&mut i),
        );
        {
            temporary!(__tmp_20: *mut Pool_Item = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).writers_;
                temporary!(
                    __tmp_20 = (std_deque_Pool_Item__std_allocator_Pool_Item__::back_43(
                        LvalueRef::bind(&raw mut (*this).items_),
                    ))
                    .as_ptr() as *mut Pool_Item
                );
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::push_back_46(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_20),
                )
            }
        };
        {
            temporary!(__tmp_21: Pool_Key = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_tree_iterator_Pool_Key__true_, bool) =
                    ZeroInitialization::zero_init();
                {
                    temporary!(__tmp_21 = Pool_Key { k: i });
                    std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::insert_38 ( LvalueRef::bind(&raw mut ( * this ) . set_ . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_21 ) , )
                };
            }
        };
        {
            temporary!(__tmp_22: Pool_Key = ZeroInitialization::zero_init());
            ( * ((  { temporary!(__tmp_22 = Pool_Key { k : i , } ); std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___ :: operator_index_5 ( LvalueRef::bind(&raw mut ( * this ) . map_ ) , RvalueRef ::bind ( & mut __tmp_22 ) , ) }   ).as_ptr() as *mut Pool_Mode ) ) = Pool_Mode_kBig
        };
        {
            temporary!(__tmp_23: Pool_Item = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).list_;
                temporary!(__tmp_23, Pool_Item::constructor_1(&raw mut __tmp_23, i));
                std_list_Pool_Item__std_allocator_Pool_Item__::push_back_45(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_23),
                )
            }
        };
        CxxVector::push_back((&mut (*this).vector_).bind_lvalue(), {
            let mut __v: Pool_Item = ZeroInitialization::zero_init();
            Pool_Item::constructor_1(&raw mut __v, i);
            __v
        });
        {
            temporary!(__tmp_24: Pool_Item = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).queue_;
                temporary!(__tmp_24, Pool_Item::constructor_1(&raw mut __tmp_24, i));
                std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::push_16(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_24),
                )
            }
        };
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Pool;
        let mut s: i32 = 0;
        {
            let mut it: std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ =
                std_deque_Pool_Item__std_allocator_Pool_Item__::rbegin_26(LvalueRef::bind(
                    &raw const (*this).items_,
                ));
            'loop_: while {
                temporary!(__tmp_25: std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ = ZeroInitialization::zero_init());
                {
                    let _a: *const std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__  = & it ;
                    temporary!(
                        __tmp_25 = std_deque_Pool_Item__std_allocator_Pool_Item__::rend_29(
                            LvalueRef::bind(&raw const (*this).items_),
                        )
                    );
                    operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_25))
                }
            } {
                'for_body: {
                    s =   (   ( s ) * ( 10 )   ) + ( ( * std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) . i )   ;
                }
                std_reverse_iterator_std___cpp2rust_deque_iterator_Pool_Item__true__ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
            }
        }
        {
            let mut __begin1: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ =
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::begin_20(LvalueRef::bind(
                    &raw const (*this).writers_,
                ));
            let mut __end1: std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ =
                std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::end_23(LvalueRef::bind(
                    &raw const (*this).writers_,
                ));
            'loop_: while {
                let _a: *const std___cpp2rust_deque_iterator_Pool_Item_ptr__true_ = &__begin1;
                operator_ne_47(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
            } {
                'for_body: {
                    let mut w: *mut Pool_Item =
                        *((std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_deref(
                            LvalueRef::bind(&raw const __begin1),
                        ))
                        .as_ptr() as *const *mut Pool_Item);
                    s += (*w).i;
                }
                std___cpp2rust_deque_iterator_Pool_Item_ptr__true_::operator_inc_7(
                    LvalueRef::bind(&raw mut __begin1),
                );
            }
        }
        {
            let mut __begin1 : std___cpp2rust_tree_iterator_Pool_Key__true_ = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::begin_19 ( LvalueRef::bind(&raw const ( * this ) . set_ . __base ) , ) ;
            let mut __end1 : std___cpp2rust_tree_iterator_Pool_Key__true_ = std___cpp2rust_tree_Pool_Key__Pool_Key__std___cpp2rust_key_of_set_Pool_Key___std_less_Pool_Key___std_allocator_Pool_Key___true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . set_ . __base ) , ) ;
            'loop_: while {
                let _a: *const std___cpp2rust_tree_iterator_Pool_Key__true_ = &__begin1;
                operator_ne_59(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
            } {
                'for_body: {
                    let k: *const Pool_Key =
                        &(*((std___cpp2rust_tree_iterator_Pool_Key__true_::operator_deref(
                            LvalueRef::bind(&raw const __begin1),
                        ))
                        .as_ptr() as *const Pool_Key));
                    s += (*k).k;
                }
                std___cpp2rust_tree_iterator_Pool_Key__true_::operator_inc_6(LvalueRef::bind(
                    &raw mut __begin1,
                ));
            }
        }
        {
            let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::begin_19 ( LvalueRef::bind(&raw const ( * this ) . map_ . __base ) , ) ;
            let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ = std___cpp2rust_tree_Pool_Key__std_pair_const_Pool_Key__Pool_Mode___std___cpp2rust_key_of_map_Pool_Key__Pool_Mode___std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode____true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . map_ . __base ) , ) ;
            'loop_: while {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_  = & __begin1 ;
                operator_ne_60(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
            } {
                'for_body: {
                    let __decomp_62 : *const (Pool_Key, Pool_Mode) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *const (Pool_Key, Pool_Mode) ) ) ;
                    let k: *const Pool_Key = &*(*__decomp_62).get::<0>();
                    let m: *const Pool_Mode = &*(*__decomp_62).get::<1>();
                    s += ((*k).k) * ((*m) as i32);
                }
                std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
            }
        }
        {
            let mut __begin1: std___cpp2rust_list_iterator_Pool_Item__true_ =
                std_list_Pool_Item__std_allocator_Pool_Item__::begin_20(LvalueRef::bind(
                    &raw const (*this).list_,
                ));
            let mut __end1: std___cpp2rust_list_iterator_Pool_Item__true_ =
                std_list_Pool_Item__std_allocator_Pool_Item__::end_23(LvalueRef::bind(
                    &raw const (*this).list_,
                ));
            'loop_: while {
                let _a: *const std___cpp2rust_list_iterator_Pool_Item__true_ = &__begin1;
                operator_ne_51(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
            } {
                'for_body: {
                    let l: *const Pool_Item =
                        &(*((std___cpp2rust_list_iterator_Pool_Item__true_::operator_deref(
                            LvalueRef::bind(&raw const __begin1),
                        ))
                        .as_ptr() as *const Pool_Item));
                    s += (*l).i;
                }
                std___cpp2rust_list_iterator_Pool_Item__true_::operator_inc_6(LvalueRef::bind(
                    &raw mut __begin1,
                ));
            }
        }
        {
            let mut it : std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ = vector_crbegin_63 ( LvalueRef ::bind ( & ( * this ) . vector_ ) , ) ;
            'loop_: while {
                temporary!(__tmp_26: std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ = ZeroInitialization::zero_init());
                {
                    let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  = & it ;
                    temporary!(__tmp_26 = vector_crend_64(LvalueRef::bind(&(*this).vector_),));
                    operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_26))
                }
            } {
                'for_body: {
                    s += ( * std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) . i ;
                }
                std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
            }
        }
        return   ( s ) + ( ( * ((std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::front_12 ( LvalueRef::bind(&raw const ( * this ) . queue_ ) , ) ).as_ptr() as *const Pool_Item ) ) . i )   ;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Pool>>) {
        let _a0 = _a0.as_ptr() as *const Pool;
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_7(
            &raw mut (*this).items_,
            LvalueRef::bind(&(*_a0).items_),
        );
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::constructor_7(
            &raw mut (*this).writers_,
            LvalueRef::bind(&(*_a0).writers_),
        );
        std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__::constructor_3(
            &raw mut (*this).set_,
            LvalueRef::bind(&(*_a0).set_),
        );
        std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_3(&raw mut (*this).map_, LvalueRef::bind(& ( * _a0 ) . map_ )) ;
        std_list_Pool_Item__std_allocator_Pool_Item__::constructor_7(
            &raw mut (*this).list_,
            LvalueRef::bind(&(*_a0).list_),
        );
        Constructor::construct(
            &raw mut (*this).vector_,
            ((&(*_a0).vector_).bind_lvalue_const(),),
        );
        std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::constructor_10(
            &raw mut (*this).queue_,
            LvalueRef::bind(&(*_a0).queue_),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Pool>) {
        let _a0 = _a0.as_ptr() as *mut Pool;
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_9(
            &raw mut (*this).items_,
            RvalueRef::bind(&mut (*_a0).items_),
        );
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::constructor_9(
            &raw mut (*this).writers_,
            RvalueRef::bind(&mut (*_a0).writers_),
        );
        std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__::constructor_4(
            &raw mut (*this).set_,
            RvalueRef::bind(&mut (*_a0).set_),
        );
        std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_4(&raw mut (*this).map_, RvalueRef::bind(& mut ( * _a0 ) . map_ )) ;
        std_list_Pool_Item__std_allocator_Pool_Item__::constructor_9(
            &raw mut (*this).list_,
            RvalueRef::bind(&mut (*_a0).list_),
        );
        Constructor::construct(
            &raw mut (*this).vector_,
            ((&mut (*_a0).vector_).bind_rvalue(),),
        );
        std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::constructor_11(
            &raw mut (*this).queue_,
            RvalueRef::bind(&mut (*_a0).queue_),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_Pool_Item__std_allocator_Pool_Item__::constructor_1(&raw mut (*this).items_);
        std_deque_Pool_Item_ptr__std_allocator_Pool_Item_ptr__::constructor_1(
            &raw mut (*this).writers_,
        );
        std_set_Pool_Key__std_less_Pool_Key___std_allocator_Pool_Key__::constructor_1(
            &raw mut (*this).set_,
        );
        std_map_Pool_Key__Pool_Mode__std_less_Pool_Key___std_allocator_std_pair_const_Pool_Key__Pool_Mode___::constructor_1(&raw mut (*this).map_) ;
        std_list_Pool_Item__std_allocator_Pool_Item__::constructor_1(&raw mut (*this).list_);
        Constructor::construct(&raw mut (*this).vector_, ());
        std_queue_Pool_Item__std_deque_Pool_Item__std_allocator_Pool_Item___::constructor_1(
            &raw mut (*this).queue_,
        );
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, Pool::constructor_1());
    Pool::add(LvalueRef::bind(&raw mut p), 3);
    Pool::add(LvalueRef::bind(&raw mut p), 4);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Pool::sum(LvalueRef::bind(&raw const p)),
    );
    0
}
pub unsafe fn allocator_allocate_65(
    self_: LvalueRef<CxxAllocator<Pool_Item>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Pool_Item {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Pool_Item>;
    return <CxxAllocator<Pool_Item> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_66(_a0: LvalueRef<Const<CxxAllocator<Pool_Item>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Pool_Item>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Pool_Item>() as u64) as usize;
}
pub unsafe fn allocator_construct_67(
    _a0: LvalueRef<CxxAllocator<Pool_Item>>,
    mut object: *mut Pool_Item,
    args: RvalueRef<Pool_Item>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *mut Pool_Item;
    {
        let __p: *mut Pool_Item = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_68(
    _a0: LvalueRef<CxxAllocator<Pool_Item>>,
    mut object: *mut Pool_Item,
    args: LvalueRef<Const<Pool_Item>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pool_Item>;
    let args = args.as_ptr() as *const Pool_Item;
    {
        let __p: *mut Pool_Item = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_69(
    _a0: LvalueRef<CxxAllocator<Pool_Item>>,
    mut object: *mut Pool_Item,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pool_Item>;
}
pub unsafe fn allocator_operator_EqualEqual_70(
    _a0: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
    _a1: LvalueRef<Const<CxxAllocator<Pool_Item>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Pool_Item>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Pool_Item>;
    return true;
}pub unsafe fn vector_crbegin_63 ( self_: LvalueRef<Const<CxxVector<Pool_Item> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____{
    let self_ = self_.as_ptr() as *const CxxVector<Pool_Item>;
    {
        temporary!(__tmp_27: RandomAccessIterator<Pool_Item> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_27 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}pub unsafe fn vector_crend_64 ( self_: LvalueRef<Const<CxxVector<Pool_Item> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____{
    let self_ = self_.as_ptr() as *const CxxVector<Pool_Item>;
    {
        temporary!(__tmp_28: RandomAccessIterator<Pool_Item> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_Pool_Item_ptr__std_vector_Pool_Item__std_allocator_Pool_Item____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_28 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
impl Swappable for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type IndirectionResult = LvalueRef<Const<Pool_Key>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Key>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const Pool_Key)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    type IndirectionResult = LvalueRef<(Pool_Key, Pool_Mode)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Pool_Key, Pool_Mode)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Pool_Key, Pool_Mode))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_list_iterator_Pool_Item__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type IndirectionResult = LvalueRef<Const<Pool_Item>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Pool_Item>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const Pool_Item)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pool_Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pool_Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pool_Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pool_Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_Pool_Key__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Pool_Key__Pool_Mode___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_Pool_Item__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
