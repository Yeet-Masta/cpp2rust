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
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char_ptr_ {
    base_: *mut libc::c_char,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__ {
    pub allocator: A_std___cpp2rust_list_node_int__,
    pub object: *mut std___cpp2rust_list_node_int_,
}
impl std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__ {
    pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<A_int_>>) {
        let other = (other.as_ptr() as *const A_int_);
        A_std___cpp2rust_list_node_int__::constructor_2_1(
            &raw mut (*this).allocator,
            LvalueRef::bind(other),
        );
        (&raw mut (*this).object).write(allocator_traits_allocate_0(
            LvalueRef::bind(&mut (*this).allocator),
            1_usize,
        ));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__);
        let mut released: *mut std___cpp2rust_list_node_int_ = (*this).object;
        (*this).object = std::ptr::null_mut();
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__);
        if !(((*this).object).is_null()) {
            ({
                let _allocator: *mut A_std___cpp2rust_list_node_int__ = &mut (*this).allocator;
                let _pointer: *mut std___cpp2rust_list_node_int_ = (*this).object;
                allocator_traits_deallocate_1(LvalueRef::bind(_allocator), _pointer, 1_usize)
            });
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___
{
    pub allocator: A_std___cpp2rust_tree_node_std_pair_const_int__int___,
    pub object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<A_std_pair_const_int__int__ >>, ) { let other = (other.as_ptr() as *const A_std_pair_const_int__int__ ); A_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_2_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_2 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___ ); let mut released : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . object ; allocator_traits_deallocate_3 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<A_int_>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = (allocator.as_ptr() as *const A_int_);
    let args = (args.as_ptr() as *mut i32);
    {
        object!(
            allocation,
            std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__::constructor_1(
                LvalueRef::bind(allocator)
            )
        );
        {
            ({
                let _allocator: *mut A_std___cpp2rust_list_node_int__ = &mut allocation.allocator;
                let _object: *mut std___cpp2rust_list_node_int_ = allocation.object;
                allocator_traits_construct_5(
                    LvalueRef::bind(_allocator),
                    _object,
                    RvalueRef::bind(args),
                )
            });
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_int___A_int__::release(
            LvalueRef::bind(&raw mut allocation),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const A_std_pair_const_int__int__);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            ({
                let _allocator: *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___ =
                    &mut allocation.allocator;
                let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
                    allocation.object;
                allocator_traits_construct_7(
                    LvalueRef::bind(_allocator),
                    _object,
                    RvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                )
            });
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const A_std_pair_const_int__int__);
    let args = (args.as_ptr() as *const (i32, i32));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            ({
                let _allocator: *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___ =
                    &mut allocation.allocator;
                let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
                    allocation.object;
                allocator_traits_construct_9(
                    LvalueRef::bind(_allocator),
                    _object,
                    LvalueRef::bind(args),
                )
            });
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const A_std_pair_const_int__int__);
    let args = (args.as_ptr() as *mut (i32, i32));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            ({
                let _allocator: *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___ =
                    &mut allocation.allocator;
                let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
                    allocation.object;
                allocator_traits_construct_11(
                    LvalueRef::bind(_allocator),
                    _object,
                    RvalueRef::bind(args),
                )
            });
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____A_std_pair_const_int__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<A_int_>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const A_int_);
    {
        if !((object).is_null()) {
            object!(
                rebound,
                A_std___cpp2rust_list_node_int__::constructor_2_1(LvalueRef::bind(allocator))
            );
            allocator_traits_destroy_13(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_1(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = (allocator.as_ptr() as *const A_std_pair_const_int__int__);
    {
        if !((object).is_null()) {
            object!(
                rebound,
                A_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_2_1(
                    LvalueRef::bind(allocator)
                )
            );
            allocator_traits_destroy_15(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_3(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_copied_16(
    allocator: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> A_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const A_std_pair_const_int__int__);
    {
        return {
            let mut __v: A_std_pair_const_int__int__ = ZeroInitialization::zero_init();
            <A_std_pair_const_int__int__ as AllocatorTraits>::select_on_container_copy_construction(
                (&raw mut __v),
                (allocator).bind_lvalue_const(),
            );
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<A_std_pair_const_int__int__>>,
    b: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> bool {
    let a = (a.as_ptr() as *const A_std_pair_const_int__int__);
    let b = (b.as_ptr() as *const A_std_pair_const_int__int__);
    {
        return ({
            let _a: *const A_std_pair_const_int__int__ = a;
            operator_eq_18(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<A_std_pair_const_int__int__>>,
    b: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> bool {
    let a = (a.as_ptr() as *const A_std_pair_const_int__int__);
    let b = (b.as_ptr() as *const A_std_pair_const_int__int__);
    {
        return __cpp2rust_same_allocator_17(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_20(
    allocator: LvalueRef<A_std_pair_const_int__int__>,
    other: LvalueRef<A_std_pair_const_int__int__>,
) {
    let allocator = (allocator.as_ptr() as *mut A_std_pair_const_int__int__);
    let other = (other.as_ptr() as *mut A_std_pair_const_int__int__);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_21(
    allocator: LvalueRef<A_std_pair_const_int__int__>,
    other: LvalueRef<Const<A_std_pair_const_int__int__>>,
) {
    let allocator = (allocator.as_ptr() as *mut A_std_pair_const_int__int__);
    let other = (other.as_ptr() as *const A_std_pair_const_int__int__);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut A_std_pair_const_int__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut A_std_pair_const_int__int__ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const A_std_pair_const_int__int__  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_14 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___A_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if ({
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_23(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_23(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (((*this).size_) < (other.size_)) {
            -1_i32
        } else {
            if (((*this).size_) > (other.size_)) {
                1
            } else {
                0
            }
        };
    }
}
pub unsafe fn operator_cmp_24(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if ((order) < (0)) {
        (libcc2rs::STRONG_ORDERING_LESS)
    } else {
        if ((order) > (0)) {
            (libcc2rs::STRONG_ORDERING_GREATER)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUIVALENT)
        }
    };
}
pub unsafe fn operator_shl_25(
    out: LvalueRef<Stream>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    return LvalueRef::bind({
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_0 = std::slice::from_raw_parts(
                        (std_basic_string_view_char__std_char_traits_char__::data(
                            LvalueRef::bind(&raw const chars),
                        )),
                        (std_basic_string_view_char__std_char_traits_char__::size(
                            LvalueRef::bind(&raw const chars),
                        ))
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                ))),
            ));
            &mut (*out)
        })
    });
}
pub static mut npos_26: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub unsafe fn operator_cmp_27(
    a: LvalueRef<Const<std_basic_string_char__std_char_traits_char___A_char__>>,
    b: LvalueRef<Const<std_basic_string_char__std_char_traits_char___A_char__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
    let b = (b.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
    return ({
        let _a: std_basic_string_view_char__std_char_traits_char__  = std_basic_string_char__std_char_traits_char___A_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char__std_char_traits_char__  = std_basic_string_char__std_char_traits_char___A_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_24(_a, _b)
    });
}
pub unsafe fn operator_shl_28(
    os: LvalueRef<Stream>,
    s: LvalueRef<Const<std_basic_string_char__std_char_traits_char___A_char__>>,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let s = (s.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
    return LvalueRef ::bind ( & mut ( * ((( { let _out: *mut Stream  = os ; operator_shl_25 ( LvalueRef ::bind ( _out ) , std_basic_string_char__std_char_traits_char___A_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , ) } ) ).as_ptr() as *mut Stream ) ) ) ;
}
pub type anon_29 = usize;
pub const anon_29___local: anon_29 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char__std_char_traits_char___A_char__ {
    data_: *mut libc::c_char,
    size_: usize,
    capacity_: usize,
    empty_: libc::c_char,
    allocator_: A_char_,
}
impl std_basic_string_char__std_char_traits_char___A_char__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<A_char_>>) {
        let allocator = (allocator.as_ptr() as *const A_char_);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write((0 as libc::c_char));
        (&raw mut (*this).allocator_).write((*allocator));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const libc::c_char,
        allocator: LvalueRef<Const<A_char_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const A_char_);
        std_basic_string_char__std_char_traits_char___A_char__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        ({
            let _chars: *const libc::c_char = chars;
            let _n: usize = std_basic_string_char__std_char_traits_char___A_char__::__length(chars);
            std_basic_string_char__std_char_traits_char___A_char__::append_56(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        });
    }
    pub unsafe fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                std_basic_string_char__std_char_traits_char___A_char__::data_113(LvalueRef::bind(
                    this,
                )),
                (*this).size_,
            );
            __v
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<libc::c_char>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
        return if (((*this).capacity_) > (anon_29___local as usize)) {
            (*this).capacity_
        } else {
            (anon_29___local as usize)
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___A_char__> {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___A_char__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut libc::c_char = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___A_char__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            });
            std_basic_string_char__std_char_traits_char___A_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char__std_char_traits_char___A_char__::__deallocate(
                LvalueRef::bind(this),
                old,
                old_capacity,
            );
        } else {
            std_basic_string_char__std_char_traits_char___A_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___A_char__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const libc::c_char)
        };
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_1 = (0 as libc::c_char));
                char_traits_eq_30(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut libc::c_char, mut from: *const libc::c_char, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*to.offset((i) as isize)) = (*from.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___A_char__);
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = (0 as libc::c_char);
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___A_char__);
        {
            let mut allocated: *mut libc::c_char = allocator_traits_allocate_31(
                LvalueRef::bind(&mut (*this).allocator_),
                (n).wrapping_add(1_usize),
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) <= (n)) {
                    'for_body: {
                        allocator_traits_construct_32(
                            LvalueRef::bind(&mut (*this).allocator_),
                            allocated.offset((i) as isize),
                        );
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut libc::c_char, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___A_char__);
        {
            if !((allocated).is_null()) {
                allocator_traits_deallocate_33(
                    LvalueRef::bind(&mut (*this).allocator_),
                    allocated,
                    (n).wrapping_add(1_usize),
                );
            }
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___A_char__);
        if ((n)
            > (std_basic_string_char__std_char_traits_char___A_char__::max_size(LvalueRef::bind(
                this,
            ))))
        {
            std::process::abort();
        }
        return if ((n)
            < ((2_usize).wrapping_mul(
                std_basic_string_char__std_char_traits_char___A_char__::capacity(LvalueRef::bind(
                    this,
                )),
            )))
            && ((n) > (anon_29___local as usize))
        {
            (2_usize).wrapping_mul(
                std_basic_string_char__std_char_traits_char___A_char__::capacity(LvalueRef::bind(
                    this,
                )),
            )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___A_char__);
        let mut capacity: usize =
            std_basic_string_char__std_char_traits_char___A_char__::__next_capacity(
                LvalueRef::bind((this).cast_const()),
                n,
            );
        let mut grown: *mut libc::c_char =
            std_basic_string_char__std_char_traits_char___A_char__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        ({
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__std_char_traits_char___A_char__::__copy(grown, _from, _n)
        });
        (*this).capacity_ = capacity;
        let mut old: *mut libc::c_char = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
}
impl Destructible for std_basic_string_char__std_char_traits_char___A_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___A_char__);
        ({
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___A_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        });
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
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_list_node_int_) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_list_link) -> *mut std___cpp2rust_list_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_int__A_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: A_int_,
}
impl std_list_int__A_int__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<A_int_>>) {
        let allocator = (allocator.as_ptr() as *const A_int_);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write((*allocator));
        std_list_int__A_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn get_allocator(this: LvalueRef<Const<Self>>) -> A_int_ {
        let this = (this.as_ptr() as *const std_list_int__A_int__);
        return (*this).allocator_;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_list_int__A_int__);
        return (*this).size_;
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_list_int__A_int__);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                std_list_int__A_int__::__new_75_int(LvalueRef::bind(this), RvalueRef::bind(value),),
                __base
            )
                as *mut std___cpp2rust_list_link);
            std_list_int__A_int__::__link(LvalueRef::bind(this), _next, _link)
        });
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__A_int__);
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while ((link) != ((*this).end_)) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__A_int__::__delete(
                LvalueRef::bind(this),
                (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_),
            );
            link = next;
        }
        std_list_int__A_int__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = (this.as_ptr() as *mut std_list_int__A_int__);
        __cpp2rust_delete_12(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__A_int__);
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__A_int__);
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std_list_int__A_int__);
        let args = (args.as_ptr() as *mut i32);
        return __cpp2rust_new_node_4(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__A_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__A_int__);
        std_list_int__A_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_34(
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
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_35(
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
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_36(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_37(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_36(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_38(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_36(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_39(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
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
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_37(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_38(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_38(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_37(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
            .value as *mut (i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_34((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_34((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: A_std_pair_const_int__int__,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); A_std_pair_const_int__int__::constructor_1(&raw mut (*this).allocator_, 0 ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_16 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); if ( { let _a: *const A_std_pair_const_int__int__  = & ( * this ) . allocator_ ; let _b: *const A_std_pair_const_int__int__  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_35 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_39 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_4: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_4, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_4 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut A_std_pair_const_int__int__  = & mut ( * this ) . allocator_ ; let _other: *const A_std_pair_const_int__int__  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const A_std_pair_const_int__int__  = & ( * this ) . allocator_ ; let _b: *const A_std_pair_const_int__int__  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut A_std_pair_const_int__int__  = & mut ( * this ) . allocator_ ; let _other: *mut A_std_pair_const_int__int__  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_20 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__std_less_int___A_std_pair_const_int__int____value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__std_less_int___A_std_pair_const_int__int____value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___A_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___A_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_map_int__int__std_less_int___A_std_pair_const_int__int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ) } }
impl Downcast<std_map_int__int__std_less_int___A_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_ ) -> *mut std_map_int__int__std_less_int___A_std_pair_const_int__int___  { (derived_ptr!(__p, std_map_int__int__std_less_int___A_std_pair_const_int__int___, __base) as *mut std_map_int__int__std_less_int___A_std_pair_const_int__int___ ) } }
impl std_map_int__int__std_less_int___A_std_pair_const_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this =
            (this.as_ptr() as *mut std_map_int__int__std_less_int___A_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_5: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_5, std_map_int__int__std_less_int___A_std_pair_const_int__int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_5 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_int__int__std_less_int___A_std_pair_const_int__int___>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std_map_int__int__std_less_int___A_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___A_std_pair_const_int__int___>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_map_int__int__std_less_int___A_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this =
            (this.as_ptr() as *mut std_map_int__int__std_less_int___A_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__int__std_less_int___A_std_pair_const_int__int___::__try_emplace_12_int(
            LvalueRef::bind(this),
            __return,
            RvalueRef::bind(key),
        );
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this =
            (this.as_ptr() as *mut std_map_int__int__std_less_int___A_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_6: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_6 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_6 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
pub static mut live_41: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut total_42: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A_int_ {
    pub id: i32,
}
impl A_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut A_int_);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_inc();
        (*libcc2rs::LazyStatic::get(&raw mut total_42)).postfix_inc();
        return ((c_malloc(
            ((n as u64).wrapping_mul((::std::mem::size_of::<i32>() as u64)) as usize),
        )) as *mut i32);
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut _a1: usize) {
        let this = (this.as_ptr() as *mut A_int_);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_dec();
        c_free((p as *mut ::libc::c_void));
    }
}
pub unsafe fn operator_eq_18(
    a: LvalueRef<Const<A_std_pair_const_int__int__>>,
    b: LvalueRef<Const<A_std_pair_const_int__int__>>,
) -> bool {
    let a = (a.as_ptr() as *const A_std_pair_const_int__int__);
    let b = (b.as_ptr() as *const A_std_pair_const_int__int__);
    return (((*a).id) == ((*b).id));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A_std_pair_const_int__int__ {
    pub id: i32,
}
impl A_std_pair_const_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut (i32, i32) {
        let this = (this.as_ptr() as *mut A_std_pair_const_int__int__);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_inc();
        (*libcc2rs::LazyStatic::get(&raw mut total_42)).postfix_inc();
        return ((c_malloc(
            ((n as u64).wrapping_mul((::std::mem::size_of::<(i32, i32)>() as u64)) as usize),
        )) as *mut (i32, i32));
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut (i32, i32), mut _a1: usize) {
        let this = (this.as_ptr() as *mut A_std_pair_const_int__int__);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_dec();
        c_free((p as *mut ::libc::c_void));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A_char_ {
    pub id: i32,
}
impl A_char_ {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut A_char_);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_inc();
        (*libcc2rs::LazyStatic::get(&raw mut total_42)).postfix_inc();
        return ((c_malloc(
            ((n as u64).wrapping_mul((::std::mem::size_of::<libc::c_char>() as u64)) as usize),
        )) as *mut libc::c_char);
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut libc::c_char, mut _a1: usize) {
        let this = (this.as_ptr() as *mut A_char_);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_dec();
        c_free((p as *mut ::libc::c_void));
    }
}
impl A_std___cpp2rust_list_node_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, o: LvalueRef<Const<A_int_>>) {
        let o = (o.as_ptr() as *const A_int_);
        (&raw mut (*this).id).write((*o).id);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A_std___cpp2rust_list_node_int__ {
    pub id: i32,
}
impl A_std___cpp2rust_list_node_int__ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_inc();
        (*libcc2rs::LazyStatic::get(&raw mut total_42)).postfix_inc();
        return ((c_malloc(
            ((n as u64)
                .wrapping_mul((::std::mem::size_of::<std___cpp2rust_list_node_int_>() as u64))
                as usize),
        )) as *mut std___cpp2rust_list_node_int_);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_list_node_int_,
        mut _a1: usize,
    ) {
        let this = (this.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_dec();
        c_free((p as *mut ::libc::c_void));
    }
}
impl A_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        o: LvalueRef<Const<A_std_pair_const_int__int__>>,
    ) {
        let o = (o.as_ptr() as *const A_std_pair_const_int__int__);
        (&raw mut (*this).id).write((*o).id);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub id: i32,
}
impl A_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        let this = (this.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_inc();
        (*libcc2rs::LazyStatic::get(&raw mut total_42)).postfix_inc();
        return ((c_malloc(
            ((n as u64).wrapping_mul(
                (::std::mem::size_of::<std___cpp2rust_tree_node_std_pair_const_int__int__>()
                    as u64),
            ) as usize),
        )) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
        mut _a1: usize,
    ) {
        let this = (this.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
        (*libcc2rs::LazyStatic::get(&raw mut live_41)).postfix_dec();
        c_free((p as *mut ::libc::c_void));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(v, (CxxVector<i32, A_int_>), |v| {
            temporary!(__tmp_7: A_int_ = ZeroInitialization::zero_init());
            Constructor::construct(
                (v),
                (
                    (temporary!(__tmp_7, A_int_::constructor_1(&raw mut __tmp_7, 3)))
                        .bind_lvalue_const(),
                ),
            )
        });
        CxxVector::push_back((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
        CxxVector::push_back((&mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
        {
            temporary!(__tmp_9: A_int_ = ZeroInitialization::zero_init());
            {
                match (({
                    {
                        (*libcc2rs::cout_unsafe()).put((((v).size()) as u64));
                    };
                    {
                        (*libcc2rs::cout_unsafe())
                            .put((*libcc2rs::LazyStatic::get(&raw mut live_41)));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_8,) => {
                        (*__tmp_8).put(
                            ((*temporary!(
                                __tmp_9,
                                Constructor::construct((&raw mut __tmp_9), ((v).get_allocator(),))
                            ))
                            .id),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
    }
    {
        object!(v, (std_list_int__A_int__), |v| {
            temporary!(__tmp_10: A_int_ = ZeroInitialization::zero_init());
            std_list_int__A_int__::constructor_2(
                v,
                LvalueRef::bind(temporary!(
                    __tmp_10,
                    A_int_::constructor_1(&raw mut __tmp_10, 3)
                )),
            )
        });
        {
            temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_11 = 1);
                std_list_int__A_int__::push_back_45(
                    LvalueRef::bind(&raw mut v),
                    RvalueRef::bind(&mut __tmp_11),
                )
            })
        };
        {
            match (({
                {
                    let mut __tmp_13 =
                        { (std_list_int__A_int__::size(LvalueRef::bind(&raw const v)) as u64) };
                    (*libcc2rs::cout_unsafe()).put((__tmp_13));
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put(((*libcc2rs::LazyStatic::get(&raw mut live_41)) > (0)));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_12,) => {
                    (*__tmp_12).put(
                        (std_list_int__A_int__::get_allocator(LvalueRef::bind(&raw const v)).id),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        object!(
            v,
            std_map_int__int__std_less_int___A_std_pair_const_int__int___::constructor_1()
        );
        {
            temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
            (*(({
                temporary!(__tmp_14 = 1);
                std_map_int__int__std_less_int___A_std_pair_const_int__int___::operator_index_4(
                    LvalueRef::bind(&raw mut v),
                    RvalueRef::bind(&mut __tmp_14),
                )
            })
            .as_ptr() as *mut i32)) = 2
        };
        {
            {
                {
                    let mut __tmp_15 = {
                        ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___A_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const v . __base ) , ) as u64 )
                    };
                    (*libcc2rs::cout_unsafe()).put((__tmp_15));
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put(((*libcc2rs::LazyStatic::get(&raw mut live_41)) > (0)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        object!(
            s,
            (std_basic_string_char__std_char_traits_char___A_char__),
            |s| {
                temporary!(__tmp_16: A_char_ = ZeroInitialization::zero_init());
                std_basic_string_char__std_char_traits_char___A_char__::constructor_10(
                    s,
                    c"a long string that is not in the buffer".as_ptr(),
                    LvalueRef::bind(temporary!(
                        __tmp_16,
                        A_char_::constructor_1(&raw mut __tmp_16, 0)
                    )),
                )
            }
        );
        match ((match (((({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_28(LvalueRef::bind(_os), LvalueRef::bind(&s))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_18,) => {
                (*__tmp_18).put(((*libcc2rs::LazyStatic::get(&raw mut live_41)) > (0)));
                &raw mut (*__tmp_18)
            }
        } as *mut Stream),)
        {
            (__tmp_17,) => {
                (*__tmp_17).put(('\n' as libc::c_char));
            }
        };
    }
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put((*libcc2rs::LazyStatic::get(&raw mut live_41)));
            };
            {
                (*libcc2rs::cout_unsafe())
                    .put(((*libcc2rs::LazyStatic::get(&raw mut total_42)) > (0)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn allocator_traits_allocate_0(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut size: usize,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = (allocator.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
    return A_std___cpp2rust_list_node_int__::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_2(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator =
        (allocator.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    return A_std___cpp2rust_tree_node_std_pair_const_int__int___::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_31(
    allocator: LvalueRef<A_char_>,
    mut size: usize,
) -> *mut libc::c_char {
    let allocator = (allocator.as_ptr() as *mut A_char_);
    return A_char_::allocate(LvalueRef::bind(&raw mut (*allocator)), size);
}
pub unsafe fn allocator_traits_deallocate_1(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut pointer: *mut std___cpp2rust_list_node_int_,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
    A_std___cpp2rust_list_node_int__::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_3(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    mut size: usize,
) {
    let allocator =
        (allocator.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    A_std___cpp2rust_tree_node_std_pair_const_int__int___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_33(
    allocator: LvalueRef<A_char_>,
    mut pointer: *mut libc::c_char,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut A_char_);
    A_char_::deallocate(LvalueRef::bind(&raw mut (*allocator)), pointer, size);
}
pub unsafe fn __allocator_construct_43(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: *mut std___cpp2rust_list_node_int_,
    args: RvalueRef<i32>,
) {
    let _a1 = (_a1.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
    let args = (args.as_ptr() as *mut i32);
    {
        let __p: *mut std___cpp2rust_list_node_int_ = (object as *mut ::libc::c_void).cast();
        std___cpp2rust_list_node_int_::constructor_1_1(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __allocator_construct_44(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    args_3: RvalueRef<std___cpp2rust_mapped>,
    args_4: RvalueRef<i32>,
) {
    let _a1 = (_a1.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    let args_3 = (args_3.as_ptr() as *mut std___cpp2rust_mapped);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(
            __p,
            (*args_3),
            RvalueRef::bind(args_4),
        );
        __p
    };
}
pub unsafe fn __allocator_construct_45(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    args: LvalueRef<Const<(i32, i32)>>,
) {
    let _a1 = (_a1.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    let args = (args.as_ptr() as *const (i32, i32));
    {
        let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn __allocator_construct_46(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    args: RvalueRef<(i32, i32)>,
) {
    let _a1 = (_a1.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    let args = (args.as_ptr() as *mut (i32, i32));
    {
        let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn __allocator_construct_47(
    mut _a0: i64,
    _a1: LvalueRef<A_char_>,
    mut object: *mut libc::c_char,
) {
    let _a1 = (_a1.as_ptr() as *mut A_char_);
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write((0 as libc::c_char));
        __p
    };
}
pub unsafe fn allocator_traits_construct_5(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: *mut std___cpp2rust_list_node_int_,
    args: RvalueRef<i32>,
) {
    let allocator = (allocator.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
    let args = (args.as_ptr() as *mut i32);
    __allocator_construct_43(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        RvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_7(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    args_2: RvalueRef<std___cpp2rust_mapped>,
    args_3: RvalueRef<i32>,
) {
    let allocator =
        (allocator.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped);
    let args_3 = (args_3.as_ptr() as *mut i32);
    __allocator_construct_44(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        RvalueRef::bind(args_2),
        RvalueRef::bind(args_3),
    );
}
pub unsafe fn allocator_traits_construct_9(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    args: LvalueRef<Const<(i32, i32)>>,
) {
    let allocator =
        (allocator.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    let args = (args.as_ptr() as *const (i32, i32));
    __allocator_construct_45(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        LvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_11(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    args: RvalueRef<(i32, i32)>,
) {
    let allocator =
        (allocator.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    let args = (args.as_ptr() as *mut (i32, i32));
    __allocator_construct_46(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        RvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_32(
    allocator: LvalueRef<A_char_>,
    mut object: *mut libc::c_char,
) {
    let allocator = (allocator.as_ptr() as *mut A_char_);
    __allocator_construct_47(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn __allocator_destroy_48(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let _a1 = (_a1.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
}
pub unsafe fn __allocator_destroy_49(
    mut _a0: i64,
    _a1: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let _a1 = (_a1.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
}
pub unsafe fn allocator_traits_destroy_13(
    allocator: LvalueRef<A_std___cpp2rust_list_node_int__>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = (allocator.as_ptr() as *mut A_std___cpp2rust_list_node_int__);
    __allocator_destroy_48(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_15(
    allocator: LvalueRef<A_std___cpp2rust_tree_node_std_pair_const_int__int___>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator =
        (allocator.as_ptr() as *mut A_std___cpp2rust_tree_node_std_pair_const_int__int___);
    __allocator_destroy_49(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn char_traits_eq_30(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_lt_23(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    {
        return ((((*a) as u8) as i32) < (((*b) as u8) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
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
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for A_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for A_int_ {
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for A_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Cpp17Allocator for A_std_pair_const_int__int__ {
    type ValueType = (i32, i32);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut (i32, i32) {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut (i32, i32), n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for A_std_pair_const_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for A_std_pair_const_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_basic_string_char__std_char_traits_char___A_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___A_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__std_char_traits_char___A_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___A_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_int__A_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__A_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__A_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__A_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut npos_26);
    libcc2rs::LazyStatic::get(&raw mut live_41);
    libcc2rs::LazyStatic::get(&raw mut total_42);
}
