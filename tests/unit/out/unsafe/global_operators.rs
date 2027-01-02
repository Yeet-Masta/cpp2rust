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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__int___true__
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false__ { type DifferenceType = isize ; type ValueType = ((i32, i32), i32) ; type Pointer = *mut ((i32, i32), i32) ; type Reference = LvalueRef<((i32, i32), i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true__ { type DifferenceType = isize ; type ValueType = ((i32, i32), i32) ; type Pointer = *const ((i32, i32), i32) ; type Reference = LvalueRef<Const<((i32, i32), i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_pair_int__int__ {
    __empty: EmptyObject,
}
impl std_less_std_pair_int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, i32)>>,
        b: LvalueRef<Const<(i32, i32)>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_pair_int__int__;
        let a = a.as_ptr() as *const (i32, i32);
        let b = b.as_ptr() as *const (i32, i32);
        return LessThanComparable::is_less((a).bind_lvalue_const(), (b).bind_lvalue_const());
    }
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
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
    args: LvalueRef<Const<((i32, i32), i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    let args = args.as_ptr() as *const ((i32, i32), i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
    args: RvalueRef<((i32, i32), i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    let args = args.as_ptr() as *mut ((i32, i32), i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_int__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_7(
    __return: *mut CxxAllocator<((i32, i32), i32)>,
    allocator: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_8(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_9(
    a: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
    b: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    let b = b.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_10(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
    b: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    let b = b.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_12(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<((i32, i32), i32)>>,
    other: LvalueRef<CxxAllocator<((i32, i32), i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<((i32, i32), i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<((i32, i32), i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_14(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_15(
    allocator: LvalueRef<CxxAllocator<((i32, i32), i32)>>,
    other: LvalueRef<Const<CxxAllocator<((i32, i32), i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<((i32, i32), i32)>;
    let other = other.as_ptr() as *const CxxAllocator<((i32, i32), i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_16(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_pair_int__int__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_pair_int__int__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<(i32, i32)>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_pair_int__int___int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_pair_int__int___int_ {
    pub unsafe fn key(value: LvalueRef<Const<((i32, i32), i32)>>) -> LvalueRef<Const<(i32, i32)>> {
        let value = value.as_ptr() as *const ((i32, i32), i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_5 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__,
    pub __allocator_: *mut CxxAllocator<((i32, i32), i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<((i32, i32), i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<((i32, i32), i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__  = ( * this ) . __node_ ; __cpp2rust_delete_6 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_int__int___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__int___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_int__int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__int____std_pair_int__int___std_allocator_std_pair_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int____std_pair_const_std_pair_int__int___int___std_allocator_std_pair_const_std_pair_int__int___int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = args.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_tree_node_std_pair_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<((i32, i32), i32)>>) {
        let args = args.as_ptr() as *const ((i32, i32), i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<((i32, i32), i32)>) {
        let args = args.as_ptr() as *mut ((i32, i32), i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<(i32, i32)>,
    ) {
        let key = key.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            Constructor::construct(&raw mut (*&raw mut (*this).value).0, ((key).bind_rvalue(),));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: ((i32, i32), i32),
}
pub unsafe fn __cpp2rust_tree_next_17(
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
pub unsafe fn __cpp2rust_tree_previous_18(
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
pub unsafe fn __cpp2rust_tree_replace_19(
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
pub unsafe fn __cpp2rust_tree_rotate_left_20(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_19(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_21(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_19(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_22(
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
                __cpp2rust_tree_rotate_left_20(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_21(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_21(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_20(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (i32, i32) {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        return (&raw mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_int__int__))
            .value as *mut (i32, i32))
            .cast_const();
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int__int___true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_int__int___true_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_int__int___true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<((i32, i32), i32)> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut ((i32, i32), i32) {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__))
            .value as *mut ((i32, i32), i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>
    {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ =
            *this;
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    type DifferenceType = isize;
    type ValueType = ((i32, i32), i32);
    type Pointer = *mut ((i32, i32), i32);
    type Reference = LvalueRef<((i32, i32), i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_
{
    type DifferenceType = isize;
    type ValueType = ((i32, i32), i32);
    type Pointer = *const ((i32, i32), i32);
    type Reference = LvalueRef<Const<((i32, i32), i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_23(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__int___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__int___true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_pair_int__int__,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_pair_int__int__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_8 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_int__int___true_, bool) , value: RvalueRef<(i32, i32) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let value =  value.as_ptr() as *mut (i32, i32)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const (i32, i32)   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_int__int__  = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__new_77_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<(i32, i32) >>, ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let key =  key.as_ptr() as *const (i32, i32)  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__lower_bound_81_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; __cpp2rust_delete_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_int__int___true_ = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_int__int___true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_int__int___true_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_pair_int__int__  = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__new_77_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const (i32, i32) ) )  as *mut (i32, i32)) ) ) , ) ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<(i32, i32) >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int__int__ ) ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_18 ( parent , ) ;
} return if std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) ) ;
;
;
__cpp2rust_tree_insert_22 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_int__int___true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_int__int___true_ = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
;
;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int__int___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; { return { temporary!(__tmp_1: (std___cpp2rust_tree_iterator_std_pair_int__int___true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_1, std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_1 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_int__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__new_77_const_struct_std_pair_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let args =  args.as_ptr() as *const (i32, i32)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_16 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_14 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_pair_int__int__,
    allocator_: CxxAllocator<((i32, i32), i32)>,
}
impl std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_pair_int__int__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_7 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<(i32, i32) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let key =  key.as_ptr() as *const (i32, i32)  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__lower_bound_81_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; __cpp2rust_delete_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; if   { let _a: *const CxxAllocator<((i32, i32), i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<((i32, i32), i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_  = & position ; temporary!(__tmp_2 = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) }   } { 'for_body: { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__  = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__new_77_struct_std_pair_const_struct_std_pair_int__int___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut ((i32, i32), i32) ) ) ) , ) ; std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<(i32, i32) >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ ) ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_18 ( parent , ) ;
} return if std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) ) ;
;
;
__cpp2rust_tree_insert_22 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_pair_int__int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
;
;
std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; { return { temporary!(__tmp_4: (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_4, std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_4 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__new_77_const_struct_std_pair_const_struct_std_pair_int__int___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_struct_std_pair_int__int___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<((i32, i32), i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let args =  args.as_ptr() as *const ((i32, i32), i32)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_std_pair_int__int___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<((i32, i32), i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let args =  args.as_ptr() as *mut ((i32, i32), i32)  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<((i32, i32), i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<((i32, i32), i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<((i32, i32), i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<((i32, i32), i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<((i32, i32), i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<((i32, i32), i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_pair_int__int___int__value_compare {
    compare_: std_less_std_pair_int__int__,
}
impl std_map_std_pair_int__int___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ { pub __base : std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_ , }
impl std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<(i32, i32) >, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___  ; let key =  key.as_ptr() as *mut (i32, i32)  ; return LvalueRef ::bind ( { temporary!(__tmp_5: (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_5, std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_5 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___  ; std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___  ; std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_, bool) , key: RvalueRef<(i32, i32) >, ) { let this =  this.as_ptr() as *mut std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___  ; let key =  key.as_ptr() as *mut (i32, i32)  ; std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___::__try_emplace_18_struct_std_pair_int__int_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_struct_std_pair_int__int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_, bool) , key: RvalueRef<(i32, i32) >, ) { let this =  this.as_ptr() as *mut std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___  ; let key =  key.as_ptr() as *mut (i32, i32)  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_6: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__int___int__  =   { temporary!(__tmp_6 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__new_77_struct_std___cpp2rust_mapped_struct_std_pair_int__int_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_6 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ { pub __base : std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_ , }
impl std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___  ;
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___  ;
        std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
pub unsafe fn operator_lt_25(
    a: LvalueRef<Const<(i32, i32)>>,
    b: LvalueRef<Const<(i32, i32)>>,
) -> bool {
    let a = a.as_ptr() as *const (i32, i32);
    let b = b.as_ptr() as *const (i32, i32);
    libc::printf(c"called\n".as_ptr() as *const libc::c_char);
    return ((*a).0) < ((*b).0);
}
pub unsafe fn operator_eq_26(
    a: LvalueRef<Const<CxxVector<i32>>>,
    b: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxVector<i32>;
    let b = b.as_ptr() as *const CxxVector<i32>;
    libc::printf(c"called ==\n".as_ptr() as *const libc::c_char);
    return true;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, std_set_std_pair_int__int___std_less_std_pair_int__int____std_allocator_std_pair_int__int___::constructor_1());
    {
        let mut i: i32 = 3;
        'loop_: while (i) > (0) {
            'for_body: {
                {
                    temporary!(__tmp_7: (i32, i32) = ZeroInitialization::zero_init());
                    {
                        let mut __v: (
                            std___cpp2rust_tree_iterator_std_pair_int__int___true_,
                            bool,
                        ) = ZeroInitialization::zero_init();
                        {
                            temporary!(__tmp_7 = (1, i));
                            std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::insert_38 ( LvalueRef::bind(&raw mut s . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_7 ) , )
                        };
                    }
                };
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_int__int___true_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %d\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::size ( LvalueRef::bind(&raw const s . __base ) , )   ,   (  * std___cpp2rust_tree_iterator_std_pair_int__int___true_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = std___cpp2rust_tree_std_pair_int__int___std_pair_int__int___std___cpp2rust_key_of_set_std_pair_int__int____std_less_std_pair_int__int____std_allocator_std_pair_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut s . __base ) , ) ) ) ) ) , )   ).1   , )
    };
    object!(v, CxxVector<(i32, i32)>, |v| Constructor::construct(
        v,
        ((&mut (CxxInitializerList::new(
            &mut ([(1, 3), (1, 2), (1, 1),]) as *const (i32, i32),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_9: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_9 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_10 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut (i32, i32) {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const (i32, i32);
                let __b = __at(__y) as *const (i32, i32);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(v).element(0_usize)).1,
    );
    {
        temporary!(__tmp_12: (i32, i32) = ZeroInitialization::zero_init());
        temporary!(__tmp_14: (i32, i32) = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*match (
                temporary!(__tmp_12 = (1, 1)) as *const (i32, i32),
                temporary!(__tmp_14 = (1, 2)) as *const (i32, i32),
            ) {
                (__tmp_11, __tmp_13) => {
                    let __a: *const _ = __tmp_11;
                    let __b: *const _ = __tmp_13;
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            })
            .1,
        )
    };
    {
        temporary!(__tmp_15: std_less_std_pair_int__int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: (i32, i32) = ZeroInitialization::zero_init());
        temporary!(__tmp_17: (i32, i32) = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_16 = (1, 1));
                temporary!(__tmp_17 = (1, 2));
                std_less_std_pair_int__int__::operator_call(
                    LvalueRef::bind(
                        &(*(temporary!(__tmp_15 = <std_less_std_pair_int__int__>::default()))),
                    ),
                    LvalueRef::bind(&mut __tmp_16),
                    LvalueRef::bind(&mut __tmp_17),
                )
            }) as i32,
        )
    };
    object!(m, std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___::constructor_1());
    {
        temporary!(__tmp_18: (i32, i32) = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_18 = ( 1  ,  1  ) ); std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_18 ) , ) }   ).as_ptr() as *mut i32 ) ) = 1
    };
    {
        temporary!(__tmp_19: (i32, i32) = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_19 = ( 1  ,  2  ) ); std_map_std_pair_int__int___int__std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int___ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_19 ) , ) }   ).as_ptr() as *mut i32 ) ) = 2
    };
    libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_tree_std_pair_int__int___std_pair_const_std_pair_int__int___int___std___cpp2rust_key_of_map_std_pair_int__int___int___std_less_std_pair_int__int____std_allocator_std_pair_const_std_pair_int__int___int____true_::size ( LvalueRef::bind(&raw const m . __base ) , )   , ) ;
    object!(w, CxxVector<CxxVector<i32>>, |w| {
        temporary!(__tmp_20: [ CxxVector<i32> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            w,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_20, {
                    Constructor::construct(
                        &raw mut (*&raw mut __tmp_20)[0],
                        (
                            (&mut (CxxInitializerList::new(&mut ([1]) as *const i32, 1)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::construct(
                        &raw mut (*&raw mut __tmp_20)[1],
                        (
                            (&mut (CxxInitializerList::new(&mut ([2]) as *const i32, 1)))
                                .bind_parameter_object(),
                        ),
                    );
                }) as *const CxxVector<i32>,
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_24: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: CxxVector<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (match (
                temporary!(
                    __tmp_22,
                    match (
                        temporary!(__tmp_24 = (w).begin())
                            as *mut RandomAccessIterator<CxxVector<i32>>,
                        temporary!(__tmp_26 = (w).end())
                            as *mut RandomAccessIterator<CxxVector<i32>>,
                        temporary!(
                            __tmp_28,
                            Constructor::construct(
                                &raw mut __tmp_28,
                                (
                                    (&mut (CxxInitializerList::new(&mut ([2,]) as *const i32, 1)))
                                        .bind_parameter_object(),
                                )
                            )
                        ) as *const CxxVector<i32>,
                    ) {
                        (__tmp_23, __tmp_25, __tmp_27) => {
                            {
                                let __it = (__tmp_23).bind_parameter_object().as_ptr();
                                let __last = (__tmp_25).bind_parameter_object().as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_27)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct(&raw mut __tmp_22, (__it.bind_rvalue(),));
                            }
                        }
                    }
                ) as *const RandomAccessIterator<CxxVector<i32>>,
                temporary!(__tmp_30 = (w).begin()) as *const RandomAccessIterator<CxxVector<i32>>,
            ) {
                (__tmp_21, __tmp_29) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_21).bind_lvalue_const(),
                        (__tmp_29).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_31: (i32, i32) = ZeroInitialization::zero_init());
        temporary!(__tmp_32: (i32, i32) = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_31 = (1, 1));
                temporary!(__tmp_32 = (1, 2));
                operator_lt_25(
                    LvalueRef::bind(&mut __tmp_31),
                    LvalueRef::bind(&mut __tmp_32),
                )
            }) as i32,
        )
    };
    0
}
pub unsafe fn allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, i32) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    return <CxxAllocator<(i32, i32)> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_29(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<i32> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_30(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_31(_a0: LvalueRef<Const<CxxAllocator<(i32, i32)>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, i32)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, i32)>() as u64) as usize;
}
pub unsafe fn allocator_max_size_32(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<i32>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<i32>>() as u64) as usize;
}
pub unsafe fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: LvalueRef<Const<(i32, i32)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: LvalueRef<Const<CxxVector<i32>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *const CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_35(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_36(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: RvalueRef<(i32, i32)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_37(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_38(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_39(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_40(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
}
pub unsafe fn allocator_destroy_41(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    type IndirectionResult = LvalueRef<((i32, i32), i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<((i32, i32), i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut ((i32, i32), i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_pair_int__int___true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__int___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
