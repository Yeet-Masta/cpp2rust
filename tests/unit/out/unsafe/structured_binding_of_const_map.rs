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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false__ { type DifferenceType = isize ; type ValueType = (i32, CxxVector<i32>) ; type Pointer = *mut (i32, CxxVector<i32>) ; type Reference = LvalueRef<(i32, CxxVector<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true__ { type DifferenceType = isize ; type ValueType = (i32, CxxVector<i32>) ; type Pointer = *const (i32, CxxVector<i32>) ; type Reference = LvalueRef<Const<(i32, CxxVector<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
    args: LvalueRef<Const<(i32, CxxVector<i32>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    let args = (args.as_ptr() as *const (i32, CxxVector<i32>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
    args: RvalueRef<(i32, CxxVector<i32>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    let args = (args.as_ptr() as *mut (i32, CxxVector<i32>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_4(
    __return: *mut CxxAllocator<(i32, CxxVector<i32>)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(i32, CxxVector<i32>)>>,
    other: LvalueRef<CxxAllocator<(i32, CxxVector<i32>)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, CxxVector<i32>)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, CxxVector<i32>)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(i32, CxxVector<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, CxxVector<i32>)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, CxxVector<i32>)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, CxxVector<i32>)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, CxxVector<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, CxxVector<i32>));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____
{
    pub __node_:
        *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____,
    pub __allocator_: *mut CxxAllocator<(i32, CxxVector<i32>)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, CxxVector<i32>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, CxxVector<i32>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, CxxVector<i32>)>>) {
        let args = (args.as_ptr() as *const (i32, CxxVector<i32>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, CxxVector<i32>)>) {
        let args = (args.as_ptr() as *mut (i32, CxxVector<i32>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Constructor::construct((&raw mut (*&raw mut (*this).value).1), ());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, CxxVector<i32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____
    {
        (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ )
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ );
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_9(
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
pub unsafe fn __cpp2rust_tree_previous_10(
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
pub unsafe fn __cpp2rust_tree_replace_11(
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
pub unsafe fn __cpp2rust_tree_rotate_left_12(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_11(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_13(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_11(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_14(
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
                __cpp2rust_tree_rotate_left_12(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_13(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_13(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_12(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, CxxVector<i32>)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ );
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, CxxVector<i32>) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ );
        return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ ) ) . value as *mut (i32, CxxVector<i32>) ) ;
    }    pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ );
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type DifferenceType = isize ; type ValueType = (i32, CxxVector<i32>) ; type Pointer = *mut (i32, CxxVector<i32>) ; type Reference = LvalueRef<(i32, CxxVector<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(i32, CxxVector<i32>)>> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ );
        return LvalueRef ::bind ( & ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ ) ) . value ) ;
    }    pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ >{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ );
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_
{
    type DifferenceType = isize;
    type ValueType = (i32, CxxVector<i32>);
    type Pointer = *const (i32, CxxVector<i32>);
    type Reference = LvalueRef<Const<(i32, CxxVector<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ );
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, CxxVector<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); if ( { let _a: *const CxxAllocator<(i32, CxxVector<i32>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, CxxVector<i32>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__new_75_struct_std_pair_const_int__class_std_vector_int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, CxxVector<i32>) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__new_75_const_struct_std_pair_const_int__class_std_vector_int____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__class_std_vector_int____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, CxxVector<i32>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let args = (args.as_ptr() as *const (i32, CxxVector<i32>) ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, CxxVector<i32>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let args = (args.as_ptr() as *mut (i32, CxxVector<i32>) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, CxxVector<i32>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, CxxVector<i32>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, CxxVector<i32>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, CxxVector<i32>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, CxxVector<i32>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, CxxVector<i32>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_vector_int___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_vector_int___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_> for std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { unsafe fn upcast(__p: *mut std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ) } }
impl Downcast<std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____> for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ ) -> *mut std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____  { (derived_ptr!(__p, std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____, __base) as *mut std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ) } }
impl std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<CxxVector<i32> > { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); let key = (key.as_ptr() as *mut i32 ); return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_3, std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  = ( { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct G { pub a : std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ , }
impl G {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const G);
        let mut t: i32 = 0;
        {
            let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::begin_19 ( LvalueRef::bind(&raw const ( * this ) . a . __base ) , ) ;
            let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ = std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . a . __base ) , ) ;
            'loop_: while ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_  = & __begin1 ;
                operator_ne_15(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
            }) {
                'for_body: {
                    let __decomp_17 : *const (i32, CxxVector<i32>) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *const (i32, CxxVector<i32>) ) ) ;
                    let n: *const i32 = &*(*__decomp_17).get::<0>();
                    let v: *const CxxVector<i32> = &*(*__decomp_17).get::<1>();
                    t = ((t as usize).wrapping_add(((*n) as usize).wrapping_add((*v).size())))
                        as i32;
                }
                std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
            }
        }
        return t;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_1(&raw mut (*this).a) ;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<G>>) {
        let _a0 = (_a0.as_ptr() as *const G);
        std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_3(&raw mut (*this).a, LvalueRef::bind(& ( * _a0 ) . a )) ;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<G>) {
        let _a0 = (_a0.as_ptr() as *mut G);
        std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_4(&raw mut (*this).a, RvalueRef::bind(& mut ( * _a0 ) . a )) ;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(g, G::constructor_1());
    {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_7: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        match ((((( { temporary!(__tmp_6 = 1 ); std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ :: operator_index_4 ( LvalueRef::bind(&raw mut g . a ) , RvalueRef ::bind ( & mut __tmp_6 ) , ) } ) ).as_ptr() as *mut CxxVector<i32> )  as *mut CxxVector<i32> ),) { (__tmp_5,) => { {CxxVector::assign_list((__tmp_5 ).bind_lvalue(), (temporary!(__tmp_7 = CxxInitializerList::new(((temporary!(__tmp_8 = [ 2 , 3 , ] )  as *const i32 )), 2) )).bind_parameter_object());} } }
    };
    {
        {
            let mut __tmp_9 = { G::f(LvalueRef::bind(&raw const g)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_9));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type IndirectionResult = LvalueRef<(i32, CxxVector<i32>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(i32, CxxVector<i32>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (i32, CxxVector<i32>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {}
