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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false__ { type DifferenceType = isize ; type ValueType = (u64, u64) ; type Pointer = *mut (u64, u64) ; type Reference = LvalueRef<(u64, u64) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true__ { type DifferenceType = isize ; type ValueType = (u64, u64) ; type Pointer = *const (u64, u64) ; type Reference = LvalueRef<Const<(u64, u64) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct msghdr {
    pub msg_name: *mut ::libc::c_void,
    pub msg_namelen: libc::socklen_t,
    pub msg_iov: *mut ::libc::iovec,
    pub msg_iovlen: usize,
    pub msg_control: *mut ::libc::c_void,
    pub msg_controllen: usize,
    pub msg_flags: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cmsghdr {
    pub cmsg_len: usize,
    pub cmsg_level: i32,
    pub cmsg_type: i32,
    pub __cmsg_data: [u8; 0],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct mmsghdr {
    pub msg_hdr: msghdr,
    pub msg_len: u32,
}
pub unsafe fn end_0(arr_: *const [u64; 4]) -> *const u64 {
    return (*arr_).as_ptr().offset((4_u64) as isize);
}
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_unsigned_long_ {
    __empty: u8,
}
impl std_less_unsigned_long_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<u64>>,
        b: LvalueRef<Const<u64>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_unsigned_long_);
        let a = (a.as_ptr() as *const u64);
        let b = (b.as_ptr() as *const u64);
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
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<u64>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(u64, u64)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut u64);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<u64>,
    args_3: LvalueRef<u64>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(u64, u64)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut u64);
    let args_3 = (args_3.as_ptr() as *mut u64);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_2_2(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<u64>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(u64, u64)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const u64);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_2_3(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    args: LvalueRef<Const<(u64, u64)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(u64, u64)>);
    let args = (args.as_ptr() as *const (u64, u64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_1_4(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    args: RvalueRef<(u64, u64)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(u64, u64)>);
    let args = (args.as_ptr() as *mut (u64, u64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__::constructor_1_5(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(u64, u64)>);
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
    __return: *mut CxxAllocator<(u64, u64)>,
    allocator: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(u64, u64)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_8(
    a: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    b: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(u64, u64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(u64, u64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_9(
    a: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
    b: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(u64, u64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(u64, u64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_10(
    allocator: LvalueRef<CxxAllocator<(u64, u64)>>,
    other: LvalueRef<CxxAllocator<(u64, u64)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(u64, u64)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(u64, u64)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_11(
    allocator: LvalueRef<CxxAllocator<(u64, u64)>>,
    other: LvalueRef<Const<CxxAllocator<(u64, u64)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(u64, u64)>);
    let other = (other.as_ptr() as *const CxxAllocator<(u64, u64)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_unsigned_long__unsigned_long_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_unsigned_long__unsigned_long_ {
    pub unsafe fn key(value: LvalueRef<Const<(u64, u64)>>) -> LvalueRef<Const<u64>> {
        let value = (value.as_ptr() as *const (u64, u64));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__,
    pub __allocator_: *mut CxxAllocator<(u64, u64)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(u64, u64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(u64, u64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = ( * this ) . __node_ ; __cpp2rust_delete_6 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____ { position : <std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long____std_pair_const_unsigned_long__unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: LvalueRef<Const<(u64, u64)>>) {
        let args = (args.as_ptr() as *const (u64, u64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args: RvalueRef<(u64, u64)>) {
        let args = (args.as_ptr() as *mut (u64, u64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<u64>,
    ) {
        let key = (key.as_ptr() as *mut u64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_u64);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<u64>,
        args: LvalueRef<u64>,
    ) {
        let key = (key.as_ptr() as *mut u64);
        let args = (args.as_ptr() as *mut u64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<u64>>,
    ) {
        let key = (key.as_ptr() as *const u64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_u64);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (u64, u64),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__)
    }
}
pub unsafe fn __cpp2rust_tree_next_12(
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
pub unsafe fn __cpp2rust_tree_previous_13(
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
pub unsafe fn __cpp2rust_tree_replace_14(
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
pub unsafe fn __cpp2rust_tree_rotate_left_15(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_14(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_16(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_14(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_17(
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
                __cpp2rust_tree_rotate_left_15(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_16(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_16(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_15(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(u64, u64)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (u64, u64) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__))
            .value as *mut (u64, u64));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ );
        (*this).__link_ = __cpp2rust_tree_next_12((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_12((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    type DifferenceType = isize;
    type ValueType = (u64, u64);
    type Pointer = *mut (u64, u64);
    type Reference = LvalueRef<(u64, u64)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_,
            >,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_
{
    type DifferenceType = isize;
    type ValueType = (u64, u64);
    type Pointer = *const (u64, u64);
    type Reference = LvalueRef<Const<(u64, u64)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_18(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_unsigned_long_,
    allocator_: CxxAllocator<(u64, u64)>,
}
impl std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_unsigned_long_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_7 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<u64 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let key = (key.as_ptr() as *const u64 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__find_81_unsigned_long ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<u64 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let key = (key.as_ptr() as *const u64 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__lower_bound_79_unsigned_long ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); __cpp2rust_delete_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); if ( { let _a: *const CxxAllocator<(u64, u64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(u64, u64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std_pair_const_unsigned_long__unsigned_long_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (u64, u64) ) ) ) , ) ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<u64 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base) as *const std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ ) ) . value ) , ) ).as_ptr() as *const u64 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<u64 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let key = (key.as_ptr() as *const u64 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const u64 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_13 ( parent , ) ;
} return if std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const u64 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const u64 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const u64 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_17 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const u64 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_unsigned_long__unsigned_long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const u64 ) ) , ) ;
;
;
std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_const_struct_std_pair_const_unsigned_long__unsigned_long__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__, __base) as *const std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_unsigned_long ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<u64 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut u64 ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_unsigned_long_ref_unsigned_long_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<u64 >, args_2: LvalueRef<u64 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut u64 ); let args_2 = (args_2.as_ptr() as *mut u64 ); return ( { let _args_2: *mut u64  = args_1 ; let _args_3: *mut u64  = args_2 ; __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( _args_2 ) , LvalueRef ::bind ( _args_3 ) , ) } ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_unsigned_long_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<u64 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const u64 ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_unsigned_long__unsigned_long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(u64, u64) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let args = (args.as_ptr() as *const (u64, u64) ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_unsigned_long__unsigned_long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(u64, u64) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let args = (args.as_ptr() as *mut (u64, u64) ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_unsigned_long ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<u64 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let key = (key.as_ptr() as *const u64 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const u64 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_unsigned_long ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<u64 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let key = (key.as_ptr() as *const u64 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__lower_bound_79_unsigned_long ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_unsigned_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const u64 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(u64, u64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(u64, u64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_11 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ >, ) -> LvalueRef<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(u64, u64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(u64, u64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(u64, u64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(u64, u64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_10 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_unsigned_long__unsigned_long__value_compare {
    compare_: std_less_unsigned_long_,
}
impl std_map_unsigned_long__unsigned_long__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { pub __base : std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ , }
impl Upcast<std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_> for std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { unsafe fn upcast(__p: *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ) -> *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ) } }
impl Downcast<std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___> for std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_ ) -> *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___  { (derived_ptr!(__p, std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___, __base) as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ) } }
impl std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<u64 >>, ) -> LvalueRef<u64 > { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *const u64 ); return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_3, std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<u64 >, ) -> LvalueRef<u64 > { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *mut u64 ); return LvalueRef ::bind ( { temporary!(__tmp_4: (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_4, std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_4 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn emplace_7_unsigned_long_ref_unsigned_long_ref_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) , key: LvalueRef<u64 >, value: LvalueRef<u64 >, ) { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *mut u64 ); let value = (value.as_ptr() as *mut u64 ); ( { let _key: *mut u64  = key ; let _args: *mut u64  = value ; std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::__try_emplace_12_unsigned_long_ref_unsigned_long_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( _key ) , LvalueRef ::bind ( _args ) , ) } ) ;
return ;
;
} pub unsafe fn try_emplace_8 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) , key: LvalueRef<Const<u64 >>, ) { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *const u64 ); std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::__try_emplace_12_const_unsigned_long_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) , key: RvalueRef<u64 >, ) { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *mut u64 ); std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::__try_emplace_12_unsigned_long ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_unsigned_long ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) , key: RvalueRef<u64 >, ) { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *mut u64 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = ( { temporary!(__tmp_5 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std___cpp2rust_mapped_unsigned_long ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_5 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} unsafe fn __try_emplace_12_unsigned_long_ref_unsigned_long_ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) , key: LvalueRef<u64 >, args: LvalueRef<u64 >, ) { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *mut u64 ); let args = (args.as_ptr() as *mut u64 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_6: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = ( { temporary!(__tmp_6 = <std___cpp2rust_mapped >::default() ); let _args_1: *mut u64  = key ; let _args_2: *mut u64  = args ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std___cpp2rust_mapped_unsigned_long_ref_unsigned_long_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_6 ) , LvalueRef ::bind ( _args_1 ) , LvalueRef ::bind ( _args_2 ) , ) } ) ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} unsafe fn __try_emplace_12_const_unsigned_long_ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_, bool) , key: LvalueRef<Const<u64 >>, ) { let this = (this.as_ptr() as *mut std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ ); let key = (key.as_ptr() as *const u64 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_7: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_unsigned_long__unsigned_long__  = ( { temporary!(__tmp_7 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__new_75_struct_std___cpp2rust_mapped_const_unsigned_long_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_7 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_unsigned_longarrarr_ {
    __empty: u8,
}
impl std_default_delete_unsigned_longarrarr_ {
    pub unsafe fn operator_call_3_unsigned_long(this: LvalueRef<Const<Self>>, mut p: *mut u64) {
        let this = (this.as_ptr() as *const std_default_delete_unsigned_longarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<u64>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u64>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_unsigned_long_ {
    __empty: u8,
}
impl std_default_delete_unsigned_long_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut u64) {
        let this = (this.as_ptr() as *const std_default_delete_unsigned_long_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<u64>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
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
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ {
    pub pointer_: *mut u64,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut u64) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_ );
        let mut deleter: std_default_delete_unsigned_longarrarr_ =
            <std_default_delete_unsigned_longarrarr_>::default();
        std_default_delete_unsigned_longarrarr_::operator_call_3_unsigned_long(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub pointer_: *mut u64,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ );
        let mut deleter: std_default_delete_unsigned_long_ =
            <std_default_delete_unsigned_long_>::default();
        std_default_delete_unsigned_long_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ );
        let mut old: *mut u64 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
        }
    }
}
impl Default for std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut u64) {
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_,
}
impl std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<u64> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
}
impl Destructible for std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut u64 = (*this).data_.pointer_;
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_longarrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ >::default() );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut u64 {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut u64 = (*this).data_.pointer_;
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_19(
    __return: *mut std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__,
    mut size: usize,
) {
    std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__::constructor_3_1(
        __return,
        Box::leak((0..size).map(|_| 0_u64).collect::<Box<[u64]>>()).as_mut_ptr(),
    );
    return;
}
pub unsafe fn add_sizes_20(mut a: usize, mut b: usize) -> usize {
    return (a).wrapping_add(b);
}
pub unsafe fn take_ulong_21(mut x: u64) -> u64 {
    return x;
}
pub unsafe fn sub_signed_22(mut a: isize, mut b: isize) -> isize {
    return ((a) - (b));
}
pub unsafe fn size_t_in_rules_23() {
    let mut s: [usize; 2] = [1_usize, 2_usize];
    swap(
        ((&mut s[(0) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut s[(1) as usize] as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    swap(
        ((&mut a as *mut usize).cast::<u64>()).bind_lvalue(),
        ((&mut b as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    assert!((((s[(0) as usize]) == (2_usize)) && ((a) == (2_usize))));
    let mut src: [i32; 3] = [1, 2, 3];
    let mut dst: [usize; 3] = [0_usize; 3];
    ({
        let _first: *mut i32 = src.as_mut_ptr();
        let _last: *mut i32 = src.as_mut_ptr().offset((3) as isize);
        copy_24(
            _first,
            _last,
            (dst.as_mut_ptr() as *mut usize).cast::<u64>(),
        )
    });
    assert!(((dst[(2) as usize]) == (3_usize)));
    let mut ar: [u64; 3] = ([1_u64, 2_u64, 3_u64]);
    object!(ar2, ([u64; 3]), |ar2| Constructor::construct(
        (ar2),
        ((&raw const *(&mut ar)).bind_lvalue_const(),)
    ));
    {
        for __i in 0..3 {
            assign!((ar2)[__i] = (ar)[__i]);
        }
    };
    object!(ar3, ([u64; 3]), |ar3| for __i in 0..3 {
        Constructor::construct(
            &raw mut (*(ar3))[__i],
            ((&raw mut (ar2)[__i]).bind_rvalue(),),
        );
    });
    {
        for __i in 0..3 {
            assign!((ar3)[__i] = RvalueRef((ar)[__i]));
        }
    };
    assert!((((ar3)[1]) == (2_u64)));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!(((mx) > (mn)));
    object!(m, std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_1());
    {
        temporary!(__tmp_8: u64 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_8 = 1_u64 ); std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ).as_ptr() as *mut u64 ) ) = 2_u64
    };
    let mut key: usize = 3_usize;
    ( * ((std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut *(&raw mut key ).cast::<u64>() ) , ) ).as_ptr() as *mut u64 ) ) = 4_u64 ;
    {
        temporary!(__tmp_10: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_9 = ({
                        temporary!(__tmp_10 = 1_u64);
                        std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_10 ) , )
                    })
                );
                temporary!(__tmp_11 = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_ne_18(
                    LvalueRef::bind(&mut __tmp_9),
                    LvalueRef::bind(&mut __tmp_11),
                )
            })
        )
    };
    {
        temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ZeroInitialization::zero_init());
        assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_12 = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , ) ) ).0 ) == ( 1_u64 ) ) ))
    };
    object!(m2, std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::constructor_4(RvalueRef::bind(& mut m )));
    assert!((( ( std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::size ( LvalueRef::bind(&raw const m2 . __base ) , ) ) == ( 2_usize ) ) ));
    let mut p: (u64, u64) = ((1 as u64), (2 as u64));
    assert!(((*(p).get_mut::<0>()) == (1_u64)));
    object!(p2, ((u64, u64)), |p2| Constructor::construct(
        (p2),
        ((&mut (((3), (4)))).bind_rvalue(),)
    ));
    let mut pi: (i32, i32) = ((5), (6));
    object!(p3, ((u64, u64)), |p3| Constructor::construct(
        (p3),
        ((&mut pi).bind_lvalue_const(),)
    ));
    AssignableFrom::assign_from((&mut p).bind_lvalue(), (&mut pi).bind_lvalue_const()).as_ptr();
    AssignableFrom::assign_from((&mut p).bind_lvalue(), (&mut (((7), (8)))).bind_rvalue()).as_ptr();
    assert!(((((p).0) == (7_u64)) && (((p2).1) == (4_u64)) && (((p3).0) == (5_u64))));
    object!(
        ua,
        (std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__),
        |ua| make_unique_19(ua, 3_usize,)
    );
    ( * ((std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(&raw const ua ) , 1_usize , ) ).as_ptr() as *mut u64 ) ) = 4_u64 ;
    assert!((( ( ( * ((std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(&raw const ua ) , 1_usize , ) ).as_ptr() as *mut u64 ) ) ) == ( 4_u64 ) ) ));
    object!(
        u,
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_1_1()
    );
    std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
        LvalueRef::bind(&raw mut u),
        (Box::leak(Box::new((3_usize as u64))) as *mut u64),
    );
    let mut up: *mut usize =
        (std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::get(LvalueRef::bind(
            &raw const u,
        )) as *mut u64)
            .cast::<usize>();
    assert!((( ( ( ( * up ) ) == ( 3_usize ) ) ) && ( ( ( ( * ((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ :: operator_deref ( LvalueRef::bind(&raw const u ) , ) ).as_ptr() as *mut u64 ) ) ) == ( 3_u64 ) ) ) ));
    object!(v, (CxxVector<u64>), |v| Constructor::construct(
        (v),
        ((3_usize),)
    ));
    CxxVector::resize((&mut v).bind_lvalue(), (5_usize));
    {
        temporary!(__tmp_13: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_13,
                Constructor::construct(
                    (&raw mut __tmp_13),
                    ((&mut ((v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_14: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((v2), ());
            let mut __pos = (*(v2)).end();
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (v2).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_14 = src.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_15 = src.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(((((v).size()) == (4_usize)) && ((*(v2).element((1_usize))) == (2_u64))));
    let mut k: usize = 9_usize;
    CxxVector::push_back((&mut v).bind_lvalue(), (k as u64));
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (k as u64));
    {
        temporary!(__tmp_16: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_16 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_17 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <u64 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(k as u64)).bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
        }
    };
    swap(
        (&mut *(v).element((0_usize))).bind_lvalue(),
        ((&mut k as *mut usize).cast::<u64>()).bind_lvalue(),
    );
    let mut big: usize = {
        temporary!(__tmp_18: u64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_18 = (k as u64));
            (*{
                let __a: *const _ = (&mut *(v).element((1_usize)));
                let __b: *const _ = (&mut __tmp_18);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize)
    };
    let elem: *mut usize = &mut *(&raw mut (*(v).element((2_usize)))).cast::<usize>();
    (*elem) = k;
    k = ((*(v).back()) as usize);
    {
        let mut __v: (
            std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_,
            bool,
        ) = ZeroInitialization::zero_init();
        ({
            let _key: *mut u64 = &mut *(&raw mut k).cast::<u64>();
            let _value: *mut u64 = &mut *(&raw mut k).cast::<u64>();
            std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___::emplace_7_unsigned_long_ref_unsigned_long_ref_0 ( LvalueRef::bind(&raw mut m2 ) , &raw mut __v , LvalueRef ::bind ( _key ) , LvalueRef ::bind ( _value ) , )
        });
    };
    {
        temporary!(__tmp_19: std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = std___cpp2rust_tree_unsigned_long__std_pair_const_unsigned_long__unsigned_long___std___cpp2rust_key_of_map_unsigned_long__unsigned_long___std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long____true_::find_54 ( LvalueRef::bind(&raw mut m2 . __base ) , LvalueRef ::bind ( & *(&raw const k ).cast::<u64>() ) , ) ) ) ) ) , ) ) ).1 ) as usize ) ) == ( k ) ) ))
    };
    ( * ((std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_3 ( LvalueRef::bind(&raw mut m2 ) , LvalueRef ::bind ( & *(&raw const k ).cast::<u64>() ) , ) ).as_ptr() as *mut u64 ) ) = ( big as u64 ) ;
    let mv : *mut usize = & mut *(&raw mut ( * ((std_map_unsigned_long__unsigned_long__std_less_unsigned_long___std_allocator_std_pair_const_unsigned_long__unsigned_long___ :: operator_index_3 ( LvalueRef::bind(&raw mut m2 ) , LvalueRef ::bind ( & *(&raw const k ).cast::<u64>() ) , ) ).as_ptr() as *mut u64 ) ) ).cast::<usize>() ;
    (*mv) = 1_usize;
    ar3[(0_usize)] = (k as u64);
    k = (ar3[(1_usize)] as usize);
    let mut pk: (u64, u64) = ((k as u64), (k as u64));
    (pk).0 = (k as u64);
    (*((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
        LvalueRef::bind(&raw const u),
    ))
    .as_ptr() as *mut u64)) = (k as u64);
    ( * ((std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__ :: operator_index ( LvalueRef::bind(&raw const ua ) , 0_usize , ) ).as_ptr() as *mut u64 ) ) = ( k as u64 ) ;
    object!(v3, (CxxVector<u64>), |v3| Constructor::construct(
        (v3),
        (
            (&mut (CxxInitializerList::new((&mut ([(k as u64), (k as u64),]) as *const u64), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_20: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v3).bind_lvalue(),
            (temporary!(
                __tmp_20,
                Constructor::construct(
                    (&raw mut __tmp_20),
                    ((&mut ((v3).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (k as u64),
        )
    };
    CxxVector::resize_value(
        (&mut v3).bind_lvalue(),
        (5_usize),
        (&mut (k as u64)).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_22: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_21, {
                    let __it = (temporary!(__tmp_22 = (v3).begin()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_23 = (v3).end()))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(k as u64)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_21), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const(),
                (&mut ((v3).end())).bind_lvalue_const()
            ))
        )
    };
    assert!(((((v3).size()) == (5_usize)) && ((big) >= (k)) && ((((pk).1) as usize) == (k))));
    object!(
        ci,
        (RandomAccessIterator<u64>),
        |ci| Constructor::construct((ci), ((&mut ((v).begin())).bind_lvalue_const(),))
    );
    assert!(
        ((*((Indirection::indirection((&mut ci).bind_lvalue_const())).as_ptr() as *const u64))
            == (9_u64))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: usize = (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize);
    assert!(((n) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize))));
    let mut ul: u64 = 10_u64;
    let mut sz: usize = 20_usize;
    let mut mixed: usize = ((sz as u64).wrapping_add(ul) as usize);
    assert!(((mixed) == (30_usize)));
    assert!(((sz) > (ul as usize)));
    assert!(((ul as usize) < (sz)));
    assert!((!((sz) == (ul as usize))));
    let mut chain: usize = ((((sz as u64).wrapping_add(ul)).wrapping_add(5_u64))
        .wrapping_add((::std::mem::size_of::<i64>() as u64)) as usize);
    assert!(
        ((chain)
            == (((((20) + (10)) + (5)) as usize)
                .wrapping_add((::std::mem::size_of::<i64>() as usize))))
    );
    let mut acc: usize = 100_usize;
    acc = ((acc as u64).wrapping_add((::std::mem::size_of::<f64>() as u64))) as usize;
    acc = (acc).wrapping_mul(2_usize);
    acc = ((acc as u64).wrapping_sub(ul)) as usize;
    assert!(
        ((acc)
            == (((((100_usize).wrapping_add((::std::mem::size_of::<f64>() as usize))) as usize)
                .wrapping_mul(2_usize) as usize)
                .wrapping_sub(10_usize)))
    );
    sz = (sz).wrapping_add(1_usize);
    assert!(((sz) == (21_usize)));
    let mut fr: usize = add_sizes_20(
        ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)) as usize),
        (ul as usize),
    );
    assert!(
        ((fr)
            == (((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
                .wrapping_add(10_usize)))
    );
    let mut fr2: u64 = take_ulong_21((sz as u64));
    assert!(((fr2) == (21_u64)));
    let mut lo: usize = (({
        temporary!(__tmp_24: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_24 = (sz as u64));
            temporary!(__tmp_25 = (::std::mem::size_of::<i64>() as u64).wrapping_add(ul));
            (*{
                let __a: *const _ = (&mut __tmp_24);
                let __b: *const _ = (&mut __tmp_25);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    let mut hi: usize = (({
        temporary!(__tmp_26: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_26 = (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)));
            (*{
                let __a: *const _ = (&mut __tmp_26);
                let __b: *const _ = (&mut ul);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    assert!(((lo) == ((::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize))));
    assert!(((hi) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize))));
    let mut bound: usize = (({
        temporary!(__tmp_27: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_28: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_27 = (sz as u64));
            temporary!(__tmp_28 = (4_usize as u64));
            (*{
                let __a: *const _ = (&mut __tmp_27);
                let __b: *const _ = (&mut __tmp_28);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }
    }) as usize);
    assert!(((bound) == (4_usize)));
    let mut data: [i32; 8] = [0_i32; 8];
    let mut count: usize = (::std::mem::size_of::<[i32; 8]>() as usize)
        .wrapping_div((::std::mem::size_of::<i32>() as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                data[(i)] = (((i).wrapping_mul(2_usize)) as i32);
            }
            i.postfix_inc();
        }
    }
    let mut total: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                total = (total).wrapping_add((data[(i)] as usize));
            }
            i.postfix_inc();
        }
    }
    assert!(((total) == (56_usize)));
    let mut cond: usize = (if ((sz) > (ul as usize)) {
        (sz as u64).wrapping_add((::std::mem::size_of::<i32>() as u64))
    } else {
        ul
    } as usize);
    assert!(((cond) == ((21_usize).wrapping_add((::std::mem::size_of::<i32>() as usize)))));
    let mut arr: [usize; 4] = [0_usize, 1_usize, 2_usize, 3_usize];
    let mut idx: usize = (if ((::std::mem::size_of::<i32>()) > (2_usize)) {
        2
    } else {
        0
    } as usize);
    assert!(((arr[(idx)]) == (2_usize)));
    let mut s1: isize = 5_isize;
    let mut s2: isize = 12_isize;
    let mut sd: isize = sub_signed_22(s1, s2);
    assert!(((sd) == (-7_i32 as isize)));
    assert!(((sd) < (0_isize)));
    let mut l: i64 = 3_i64;
    let mut sm: isize = (((s2 as i64) + (l)) as isize);
    assert!(((sm) == (15_isize)));
    assert!(((sm) > (l as isize)));
    let mut smin: isize = {
        temporary!(__tmp_29: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_30: i64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_29 = (sd as i64));
            temporary!(__tmp_30 = (sm as i64));
            (*{
                let __a: *const _ = (&mut __tmp_29);
                let __b: *const _ = (&mut __tmp_30);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as isize)
    };
    let mut smax: isize = {
        temporary!(__tmp_31: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_32: i64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_31 = (sd as i64));
            temporary!(__tmp_32 = (sm as i64));
            (*{
                let __a: *const _ = (&mut __tmp_31);
                let __b: *const _ = (&mut __tmp_32);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as isize)
    };
    assert!(((smin) == (-7_i32 as isize)));
    assert!(((smax) == (15_isize)));
    let mut delta: isize = ((sz as isize) - (ul as isize));
    assert!(((delta) == (11_isize)));
    let mut a64: i64 = 100_i64;
    let mut b: isize = 30_isize;
    a64 -= (b as i64);
    assert!(((a64) == (70_i64)));
    a64 += (b as i64);
    assert!(((a64) == (100_i64)));
    let mut c: isize = (-20_i32 as isize);
    a64 -= (c as i64);
    assert!(((a64) == (120_i64)));
    assert!(((((n).wrapping_rem(7_usize)) as i32) == (1)));
    let mx: usize = 5_usize;
    let mut mins: [usize; 4] = {
        temporary!(__tmp_33: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_34: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_35: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: u64 = ZeroInitialization::zero_init());
        [
            0_usize,
            (({
                temporary!(__tmp_33 = 1_u64);
                temporary!(__tmp_34 = (mx as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_33);
                    let __b: *const _ = (&mut __tmp_34);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize),
            (({
                temporary!(__tmp_35 = (mx as u64));
                temporary!(__tmp_36 = ((mx).wrapping_sub(3_usize) as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_35);
                    let __b: *const _ = (&mut __tmp_36);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize),
            mx,
        ]
    };
    assert!(((mins[(1) as usize]) == (1_usize)));
    assert!(((mins[(2) as usize]) == (2_usize)));
    let mut pr: (u64, i32) = ((sz as u64), (1));
    assert!((((pr).0) == (21_u64)));
    let sizes: [usize; 4] = [1_usize, 2_usize, 3_usize, 4_usize];
    let mut sizes_end: *const usize =
        (end_0(&*(&raw const sizes).cast::<[u64; 4]>()) as *const u64).cast::<usize>();
    assert!(
        ((((sizes_end as usize)
            .wrapping_sub(sizes.as_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<usize>().cast_signed()) as i64)
            == (4_i64))
    );
    assert!(((*(sizes_end.offset(-((1) as isize)))) == (4_usize)));
    let mut set: ::libc::fd_set = std::mem::zeroed::<::libc::fd_set>();
    libc::FD_ZERO((&mut set as *mut ::libc::fd_set));
    libc::FD_SET((3), (&mut set as *mut ::libc::fd_set));
    assert!((libc::FD_ISSET((3), ((&mut set as *mut ::libc::fd_set).cast_const())) as i32 != 0));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 42;
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (42)));
    assert!(((u32::from_be((u32::to_be((7_u32))))) == (7_u32)));
    size_t_in_rules_23();
    return 0;
}
pub unsafe fn copy_24(mut first: *mut i32, mut last: *mut i32, mut out: *mut u64) -> *mut u64 {
    'loop_: while ((first) != (last)) {
        'for_body: {
            (*out) = ((*first) as u64);
            out.prefix_inc();
        }
        first.prefix_inc();
    }
    return out;
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    type IndirectionResult = LvalueRef<(u64, u64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(u64, u64)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (u64, u64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_unsigned_long__unsigned_long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_longarrarr__std_default_delete_unsigned_longarrarr__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
