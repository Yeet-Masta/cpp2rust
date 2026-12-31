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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_filesystem_path_ {
    __empty: u8,
}
impl std_hash_std_filesystem_path_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_hash_std_filesystem_path_);
        let p = (p.as_ptr() as *const std_filesystem_path);
        return hash_value_0(LvalueRef::bind(p));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_filesystem_path_ {
    __empty: u8,
}
impl std_equal_to_std_filesystem_path_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_std_filesystem_path_);
        let a = (a.as_ptr() as *const std_filesystem_path);
        let b = (b.as_ptr() as *const std_filesystem_path);
        return ({
            let _a: *const std_filesystem_path = a;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_filesystem_path_ {
    __empty: u8,
}
impl std_less_std_filesystem_path_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_filesystem_path_);
        let a = (a.as_ptr() as *const std_filesystem_path);
        let b = (b.as_ptr() as *const std_filesystem_path);
        return ({
            let _a: *const std_filesystem_path = a;
            operator_lt_2(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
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
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {
    base_: std___cpp2rust_tree_iterator_std_filesystem_path__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__
{
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    let args = (args.as_ptr() as *const std_filesystem_path);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    let args = (args.as_ptr() as *const std_filesystem_path);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    let args = (args.as_ptr() as *mut std_filesystem_path);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<std_filesystem_path>,
) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    let args = (args.as_ptr() as *mut std_filesystem_path);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    let args = (args.as_ptr() as *mut std_filesystem_path);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_filesystem_path_ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_filesystem_path_>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: *mut std___cpp2rust_tree_node_std_filesystem_path_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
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
pub unsafe fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: *mut std___cpp2rust_hash_node_std_filesystem_path_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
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
pub unsafe fn __cpp2rust_copied_10(
    __return: *mut CxxAllocator<std_filesystem_path>,
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_11(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    let b = (b.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_12(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    let b = (b.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<CxxAllocator<std_filesystem_path>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<std_filesystem_path>);
    let other = (other.as_ptr() as *mut CxxAllocator<std_filesystem_path>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_14(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<std_filesystem_path>);
    let other = (other.as_ptr() as *const CxxAllocator<std_filesystem_path>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_filesystem_path_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_std_filesystem_path_ {
    pub unsafe fn key(
        value: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let value = (value.as_ptr() as *const std_filesystem_path);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_filesystem_path_,
    pub __allocator_: *mut CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); let mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_filesystem_path> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<std_filesystem_path>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_filesystem_path_  = ( * this ) . __node_ ; __cpp2rust_delete_8 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    pub __node_: *mut std___cpp2rust_hash_node_std_filesystem_path_,
    pub __allocator_: *mut CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<std_filesystem_path> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<std_filesystem_path>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_filesystem_path_  = ( * this ) . __node_ ; __cpp2rust_delete_9 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_tree_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub position : std___cpp2rust_hash_iterator_std_filesystem_path__true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_hash_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = (args.as_ptr() as *const std_filesystem_path);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<std_filesystem_path>) {
        let args = (args.as_ptr() as *mut std_filesystem_path);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<std_filesystem_path>) {
        let args = (args.as_ptr() as *mut std_filesystem_path);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        std_filesystem_path::constructor_3(&raw mut (*this).value, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_hash_node_std_filesystem_path_ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: std_filesystem_path,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_filesystem_path_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_filesystem_path_,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_filesystem_path_> for std___cpp2rust_hash_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_hash_link,
    ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ {
        (derived_ptr!(__p, std___cpp2rust_hash_node_std_filesystem_path_, __base)
            as *mut std___cpp2rust_hash_node_std_filesystem_path_)
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_filesystem_path_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_filesystem_path_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        std_filesystem_path::constructor_3(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_15(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_16))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_17))[((first).wrapping_add(half))]
            as usize)
            < (n))
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if ((first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        ((*libcc2rs::LazyStatic::get(&raw mut primes_17))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_filesystem_path__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_filesystem_path_,
                __base
            ) as *mut std___cpp2rust_hash_node_std_filesystem_path_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_filesystem_path__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_filesystem_path__true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_filesystem_path__true_);
        let mut old: std___cpp2rust_hash_iterator_std_filesystem_path__true_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_18(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_filesystem_path__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_filesystem_path__true_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_filesystem_path_,
    equal_: std_equal_to_std_filesystem_path_,
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_filesystem_path_ >>, equal: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<std_filesystem_path> ); let hash = (hash.as_ptr() as *const std_hash_std_filesystem_path_ ); let equal = (equal.as_ptr() as *const std_equal_to_std_filesystem_path_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<std_filesystem_path> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _first: *const std_filesystem_path  = (( * values ) ).begin() ; let _last: *const std_filesystem_path  = (( * values ) ).end() ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_all_72_const_class_std_filesystem_path_ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_10 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn insert_35 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool) , value: LvalueRef<Const<std_filesystem_path >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let value = (value.as_ptr() as *const std_filesystem_path ); { let mut code : usize = std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_82_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const std_filesystem_path ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((( { let _node: *mut std___cpp2rust_hash_node_std_filesystem_path_  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_69_const_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this ) , _node , code , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let key = (key.as_ptr() as *const std_filesystem_path ); return std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__count_81_class_std_filesystem_path ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); __cpp2rust_delete_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_filesystem_path__true_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_hash_iterator_std_filesystem_path__true_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_hash_iterator_std_filesystem_path__true_  = & position ; temporary!(__tmp_0 = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_filesystem_path_  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_69_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_filesystem_path ) )  as *mut std_filesystem_path) ) ) , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *const std___cpp2rust_hash_node_std_filesystem_path_ ) ) . value ) , ) ).as_ptr() as *const std_filesystem_path ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *const std___cpp2rust_hash_node_std_filesystem_path_ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_15 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool) , mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let mut code : usize = std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_filesystem_path_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_82_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_69_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_69_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let args = (args.as_ptr() as *const std_filesystem_path ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_69_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_filesystem_path >, ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let args = (args.as_ptr() as *mut std_filesystem_path ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_69_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let args = (args.as_ptr() as *mut std_filesystem_path ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_72_const_class_std_filesystem_path_ptr ( this: LvalueRef<Self> , mut first : *const std_filesystem_path , mut last : *const std_filesystem_path , mut buckets : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); { } ( { let _count: usize  = std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
'loop_: while ( ( first ) != ( last ) ) { { let mut __v: (std___cpp2rust_hash_iterator_std_filesystem_path__true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_35 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __count_81_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let key = (key.as_ptr() as *const std_filesystem_path ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const std_filesystem_path  = key ; let _code: usize  = std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_82_class_std_filesystem_path ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_82_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_filesystem_path_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let key = (key.as_ptr() as *const std_filesystem_path ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_filesystem_path_ = (derived_ptr!(link , std___cpp2rust_hash_node_std_filesystem_path_, __base) as *mut std___cpp2rust_hash_node_std_filesystem_path_ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_14 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_filesystem_path>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_16: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_17: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_1 = (0 as libc::c_char));
                char_traits_eq_20(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_22: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub type anon_23 = usize;
pub const anon_23___local: anon_23 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    data_: *mut i32,
    size_: usize,
    capacity_: usize,
    empty_: i32,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = (other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const i32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        });
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if (((*this).capacity_) > (anon_23___local as usize)) {
            (*this).capacity_
        } else {
            (anon_23___local as usize)
        };
    }
    pub unsafe fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( & ( * std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ) ) ;
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            });
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            ({
                let _n: usize = ({
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                });
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this ) , _n , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const i32)
        };
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_2 = 0_i32);
                char_traits_eq_24(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_2),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut i32, mut from: *const i32, mut n: usize) {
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i32, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ( ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) ) ) { std::process::abort() ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_23___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        });
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ((first) != (last)) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) , ( ( * first ) as i32 ) , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub static mut preferred_separator_25: libcc2rs::LazyStatic<libc::c_char> =
    libcc2rs::LazyStatic::new(|| unsafe { ('/' as libc::c_char) });
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub unsafe fn operator_div_26(
    __return: *mut std_filesystem_path,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = (a.as_ptr() as *const std_filesystem_path);
    let b = (b.as_ptr() as *const std_filesystem_path);
    let mut result: std_filesystem_path = (*a).clone();
    let _dtor_result = DestroyGuard::new(&raw mut result);
    std_filesystem_path::operator_div_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    std_filesystem_path::constructor_3(__return, RvalueRef::bind(&mut result));
    return;
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path);
    let b = (b.as_ptr() as *const std_filesystem_path);
    return ((std_filesystem_path::compare_45(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    )) == (0));
}
pub unsafe fn operator_ne_27(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path);
    let b = (b.as_ptr() as *const std_filesystem_path);
    return ((std_filesystem_path::compare_45(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    )) != (0));
}
pub unsafe fn operator_lt_2(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path);
    let b = (b.as_ptr() as *const std_filesystem_path);
    return ((std_filesystem_path::compare_45(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    )) < (0));
}
pub unsafe fn operator_le_28(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path);
    let b = (b.as_ptr() as *const std_filesystem_path);
    return ((std_filesystem_path::compare_45(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    )) <= (0));
}
pub unsafe fn operator_gt_29(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path);
    let b = (b.as_ptr() as *const std_filesystem_path);
    return ((std_filesystem_path::compare_45(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    )) > (0));
}
pub unsafe fn operator_ge_30(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path);
    let b = (b.as_ptr() as *const std_filesystem_path);
    return ((std_filesystem_path::compare_45(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    )) >= (0));
}
pub unsafe fn operator_shl_31(
    os: LvalueRef<Stream>,
    p: LvalueRef<Const<std_filesystem_path>>,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let p = (p.as_ptr() as *const std_filesystem_path);
    return LvalueRef::bind({
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_3,
                    std_filesystem_path::__cpp2rust_quoted(
                        LvalueRef::bind(&raw const (*p)),
                        &raw mut __tmp_3,
                    )
                ))),
            ));
            &mut (*os)
        })
    });
}
pub unsafe fn operator_shr_32(
    is: LvalueRef<Stream>,
    p: LvalueRef<std_filesystem_path>,
) -> LvalueRef<Stream> {
    let is = (is.as_ptr() as *mut Stream);
    let p = (p.as_ptr() as *mut std_filesystem_path);
    let mut text: Vec<libc::c_char> = vec![0];
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut c: libc::c_char = ('\0' as libc::c_char);
    if (*{
        (*is).extract((&mut c));
        &mut (*is)
    })
    .is_failed()
    {
        return LvalueRef::bind(is);
    }
    if ((c as i32) == (('\"' as libc::c_char) as i32)) {
        'loop_: while (!(*{
            (*is).get_char((&mut c));
            &mut (*is)
        })
        .is_failed())
            && ((c as i32) != (('\"' as libc::c_char) as i32))
        {
            if ((c as i32) == (('\\' as libc::c_char) as i32))
                && ((*{
                    (*is).get_char((&mut c));
                    &mut (*is)
                })
                .is_failed())
            {
                break;
            }
            {
                (text).pop();
                (text).push((c));
                (text).push(0)
            };
        }
    } else {
        {
            (*is).unget();
        };
        {
            (*is).extract_string((&mut text));
        };
    }
    {
        temporary!(__tmp_4: std_filesystem_path = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_4,
                std_filesystem_path::constructor_5(
                    &raw mut __tmp_4,
                    LvalueRef::bind(&text),
                    std_filesystem_path_format_auto_format
                )
            );
            assign!((*p) = RvalueRef(__tmp_4))
        })
    };
    return LvalueRef::bind(is);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_filesystem_path {
    pathname_: Vec<libc::c_char>,
}
impl std_filesystem_path {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pathname_).write(vec![0]);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_path>) {
        let other = (other.as_ptr() as *mut std_filesystem_path);
        (&raw mut (*this).pathname_).write(std::mem::replace((&mut (*other).pathname_), vec![0]));
        {
            ((*other).pathname_).clear();
            ((*other).pathname_).push(0)
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        s: RvalueRef<Vec<libc::c_char>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).pathname_).write(std::mem::replace((&mut (*s)), vec![0]));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).pathname_).write((*s).clone());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_5: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_5 = CxxAllocator::zero_init());
                basic_string_construct_33(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&s),
                    LvalueRef::bind(&mut __tmp_5),
                )
            })
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        mut s: *const libc::c_char,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(
            std::slice::from_raw_parts((s), (0..).take_while(|&i| *(s).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        mut s: *const i32,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_7: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_6, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_6, s , LvalueRef::bind(temporary!(__tmp_7 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_6),
                )
            })
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = (s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_filesystem_path::__cpp2rust_encode(&raw mut (*this).pathname_, LvalueRef::bind(s));
    }
    pub unsafe fn operator_assign_13(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        {
            (*this).pathname_ = std::mem::replace((&mut (*s)), vec![0]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_14(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        {
            (*this).pathname_ = ((*s).clone());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_15(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        {
            let mut __s = ::std::slice::from_raw_parts((s), libc::strlen((s))).to_vec();
            __s.push(0);
            ((*this).pathname_) = __s;
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_16(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_13(
                LvalueRef::bind(&raw mut (*this)),
                RvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_17(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_14(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_18(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_15(LvalueRef::bind(&raw mut (*this)), s))
                .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let p = (p.as_ptr() as *const std_filesystem_path);
        if (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*p))))
            || (std_filesystem_path::empty(LvalueRef::bind((this).cast_const())))
        {
            return LvalueRef::bind(
                &mut (*((assign!((*this) = (*p))).as_ptr() as *mut std_filesystem_path)),
            );
        }
        if std_filesystem_path::has_filename(LvalueRef::bind((this).cast_const())) {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push(('/' as libc::c_char));
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let p = (p.as_ptr() as *const std_filesystem_path);
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_add_assign_23(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let p = (p.as_ptr() as *const std_filesystem_path);
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        {
            ((*this).pathname_).append_chars((*s).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_25(
        this: LvalueRef<Self>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        basic_string_operator_PlusEqual_34(
            LvalueRef::bind(&mut (*this).pathname_),
            LvalueRef::bind(&s),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_26(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        {
            let __s = ::std::slice::from_raw_parts((s), libc::strlen((s))).to_vec();
            ((*this).pathname_).append_chars(&__s);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_27(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        {
            let mut __tmp_8 = { c };
            ((*this).pathname_).pop();
            ((*this).pathname_).push((__tmp_8));
            ((*this).pathname_).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let p = (p.as_ptr() as *const std_filesystem_path);
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_add_assign_23(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        {
            ((*this).pathname_).clear();
            ((*this).pathname_).push(0)
        };
    }
    pub unsafe fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        {
            let mut __tmp_9 =
                { std_filesystem_path::filename_position(LvalueRef::bind((this).cast_const())) };
            ((*this).pathname_).replace_chars((__tmp_9), (usize::MAX), &[]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let replacement = (replacement.as_ptr() as *const std_filesystem_path);
        std_filesystem_path::remove_filename(LvalueRef::bind(this));
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(replacement),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let replacement = (replacement.as_ptr() as *const std_filesystem_path);
        let position: usize =
            std_filesystem_path::extension_position(LvalueRef::bind((this).cast_const()));
        if ((position) != (usize::MAX)) {
            {
                ((*this).pathname_).replace_chars((position), (usize::MAX), &[]);
            };
        }
        if (!(std_filesystem_path::empty(LvalueRef::bind(&raw const (*replacement)))))
            && (((&(*replacement)).pathname_[(0_usize)] as i32) != (('.' as libc::c_char) as i32))
        {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push(('.' as libc::c_char));
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*replacement).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let other = (other.as_ptr() as *mut std_filesystem_path);
        ({
            let _self_: *mut Vec<libc::c_char> = &mut (*this).pathname_;
            let _other: *mut Vec<libc::c_char> = &mut (*other).pathname_;
            basic_string_swap_35(LvalueRef::bind(_self_), LvalueRef::bind(_other))
        });
    }
    pub unsafe fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return LvalueRef::bind(&(*this).pathname_);
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return ((*this).pathname_).as_ptr();
    }
    pub unsafe fn to_Veclibcc_char(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        std_filesystem_path::__cpp2rust_decode(__return, LvalueRef::bind(&(*this).pathname_));
        return;
    }
    pub unsafe fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        std_filesystem_path::wstring(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn compare_46(
        this: LvalueRef<Const<Self>>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        return {
            temporary!(__tmp_10: std_filesystem_path = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_10,
                    std_filesystem_path::constructor_5(
                        &raw mut __tmp_10,
                        LvalueRef::bind(s),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_45(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut __tmp_10),
                )
            })
        };
    }
    pub unsafe fn compare_47(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return {
            temporary!(__tmp_11: std_filesystem_path = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_11,
                    std_filesystem_path::constructor_6(
                        &raw mut __tmp_11,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_45(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut __tmp_11),
                )
            })
        };
    }
    pub unsafe fn compare_48(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> i32 {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return {
            temporary!(__tmp_12: std_filesystem_path = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_12,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_12,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_45(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut __tmp_12),
                )
            })
        };
    }
    pub unsafe fn root_name(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        std_filesystem_path::constructor_1(__return);
        return;
    }
    pub unsafe fn root_directory(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_7(
                __return,
                c"/".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return);
        };
        return;
    }
    pub unsafe fn root_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        std_filesystem_path::root_directory(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn relative_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        {
            temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_13 = {
                        let mut __tmp_14 =
                            { std_filesystem_path::relative_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_14)
                            ..::std::cmp::min(
                                (__tmp_14).saturating_add((usize::MAX)),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn parent_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        if !(std_filesystem_path::has_relative_path(LvalueRef::bind(this))) {
            __return.write((*this).clone());
            return;
        }
        let mut end: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        'loop_: while ((end) > (0_usize))
            && (((&(*this)).pathname_[((end).wrapping_sub(1_usize))] as i32)
                == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if ((end) == (0_usize))
                && (std_filesystem_path::has_root_directory(LvalueRef::bind(this)))
            {
                std_filesystem_path::constructor_7(
                    __return,
                    c"/".as_ptr(),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_15 = {
                            let __range = (0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add((end)),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn filename(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        {
            temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_16 = {
                        let mut __tmp_17 =
                            { std_filesystem_path::filename_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_17)
                            ..::std::cmp::min(
                                (__tmp_17).saturating_add((usize::MAX)),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn stem(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let end: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_18 = if ((end) == (usize::MAX)) {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add((usize::MAX)),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(((end).wrapping_sub(start))),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn extension(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let start: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if ((start) == (usize::MAX)) {
                std_filesystem_path::constructor_1(__return);
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_19 = {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add((usize::MAX)),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return ((*this).pathname_).len() <= 1;
    }
    pub unsafe fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return false;
    }
    pub unsafe fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return (!(((*this).pathname_).len() <= 1))
            && (((&(*this)).pathname_[(0_usize)] as i32) == (('/' as libc::c_char) as i32));
    }
    pub unsafe fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return ((std_filesystem_path::relative_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1));
    }
    pub unsafe fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return {
            temporary!(__tmp_20: std_filesystem_path = ZeroInitialization::zero_init());
            !(std_filesystem_path::empty(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_20,
                    std_filesystem_path::parent_path(LvalueRef::bind(this), &raw mut __tmp_20,)
                ))),
            )))
        };
    }
    pub unsafe fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return ((std_filesystem_path::filename_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1));
    }
    pub unsafe fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return std_filesystem_path::has_filename(LvalueRef::bind(this));
    }
    pub unsafe fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return ((std_filesystem_path::extension_position(LvalueRef::bind(this))) != (usize::MAX));
    }
    pub unsafe fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_filesystem_path);
        return !(std_filesystem_path::has_root_directory(LvalueRef::bind(this)));
    }
    pub unsafe fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let base = (base.as_ptr() as *const std_filesystem_path);
        object!(result, (std_filesystem_path), |result| {
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this),
                result,
                LvalueRef::bind(base),
            )
        });
        __return.write(
            (*if std_filesystem_path::empty(LvalueRef::bind(&raw const result)) {
                (&(*this) as *const std_filesystem_path)
            } else {
                (&result as *const std_filesystem_path)
            })
            .clone(),
        );
        return;
    }
    pub unsafe fn __cpp2rust_quoted(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
    ) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let mut result: Vec<libc::c_char> = vec![('\"' as libc::c_char); (1_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (((*this).pathname_).len() - 1)) {
                'for_body: {
                    if (((&(*this)).pathname_[(i)] as i32) == (('\"' as libc::c_char) as i32))
                        || (((&(*this)).pathname_[(i)] as i32) == (('\\' as libc::c_char) as i32))
                    {
                        {
                            (result).pop();
                            (result).push(('\\' as libc::c_char));
                            (result).push(0)
                        };
                    }
                    {
                        let mut __tmp_21 = { (&(*this)).pathname_[(i)] };
                        (result).pop();
                        (result).push((__tmp_21));
                        (result).push(0)
                    };
                }
                i.prefix_inc();
            }
        }
        {
            (result).pop();
            (result).push(('\"' as libc::c_char));
            (result).push(0)
        };
        __return.write(std::mem::replace((&mut result), vec![0]));
        return;
    }
    unsafe fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let separator: usize =
            ((*this).pathname_).rfind_chars(&[('/' as libc::c_char)], (usize::MAX));
        return if ((separator) == (usize::MAX)) {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    unsafe fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let dot: usize = ((*this).pathname_).rfind_chars(&[('.' as libc::c_char)], (usize::MAX));
        if ((dot) == (usize::MAX))
            || ((dot) <= (start))
            || (((dot) == ((start).wrapping_add(1_usize)))
                && (((&(*this)).pathname_[(start)] as i32) == (('.' as libc::c_char) as i32))
                && (((dot).wrapping_add(1_usize)) == (((*this).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    unsafe fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let mut position: usize = 0_usize;
        'loop_: while ((position) < (((*this).pathname_).len() - 1))
            && (((&(*this)).pathname_[(position)] as i32) == (('/' as libc::c_char) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    unsafe fn __cpp2rust_encode(
        __return: *mut Vec<libc::c_char>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = (s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while ( ( i ) < ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * s ) ) , ) ) ) { 'for_body: { let c : u32 = ( ( * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind(&raw const ( * s ) ) , i , ) ).as_ptr() as *const i32 ) ) as u32 ) ;
;
;
if ( ( c ) < ( 128_u32 ) ) { {(result ).pop(); (result ).push((( c as libc::c_char ) )); (result ).push(0)} ;
break 'for_body ;
} if ( ( c ) < ( 2048_u32 ) ) { {(result ).pop(); (result ).push((( ( ( ( 192_u32 ) | ( ( ( ( c ) >> ( 6 ) ) ) ) ) ) as libc::c_char ) )); (result ).push(0)} ;
} else { if ( ( c ) < ( 65536_u32 ) ) { {(result ).pop(); (result ).push((( ( ( ( 224_u32 ) | ( ( ( ( c ) >> ( 12 ) ) ) ) ) ) as libc::c_char ) )); (result ).push(0)} ;
} else { {(result ).pop(); (result ).push((( ( ( ( 240_u32 ) | ( ( ( ( c ) >> ( 18 ) ) ) ) ) ) as libc::c_char ) )); (result ).push(0)} ;
{(result ).pop(); (result ).push((( ( ( ( 128_u32 ) | ( ( ( ( ( ( ( c ) >> ( 12 ) ) ) ) & ( 63_u32 ) ) ) ) ) ) as libc::c_char ) )); (result ).push(0)} ;
} {(result ).pop(); (result ).push((( ( ( ( 128_u32 ) | ( ( ( ( ( ( ( c ) >> ( 6 ) ) ) ) & ( 63_u32 ) ) ) ) ) ) as libc::c_char ) )); (result ).push(0)} ;
} {(result ).pop(); (result ).push((( ( ( ( 128_u32 ) | ( ( ( ( c ) & ( 63_u32 ) ) ) ) ) ) as libc::c_char ) )); (result ).push(0)} ;
} i .prefix_inc() ;
}
        }
        __return.write(std::mem::replace((&mut result), vec![0]));
        return;
    }
    unsafe fn __cpp2rust_decode(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        object!(result, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*s).len() - 1)) {
            let first: u32 = (((&(*s))[(i)] as u8) as u32);
            let length: usize = (if ((first) < (128_u32)) {
                1
            } else {
                if ((first) < (224_u32)) {
                    2
                } else {
                    if ((first) < (240_u32)) { 3 } else { 4 }
                }
            } as usize);
            let mut c: u32 = if ((length) == (1_usize)) {
                first
            } else {
                ((first) & ((255_u32) >> ((length).wrapping_add(1_usize))))
            };
            {
                let mut j: usize = 1_usize;
                'loop_: while ((j) < (length)) && (((i).wrapping_add(j)) < ((*s).len() - 1)) {
                    'for_body: {
                        c = (((c) << (6))
                            | ((((&(*s))[((i).wrapping_add(j))] as u8) as u32) & (63_u32)));
                    }
                    j.prefix_inc();
                }
            }
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut result),
                (c as i32),
            );
            i = (i).wrapping_add(length);
        }
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __return,
            RvalueRef::bind(&mut result),
        );
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = (this.as_ptr() as *mut std_filesystem_path);
        let other = (other.as_ptr() as *mut std_filesystem_path);
        if ((this) != (other)) {
            {
                (*this).pathname_ = std::mem::replace((&mut (*other).pathname_), vec![0]);
            };
            {
                ((*other).pathname_).clear();
                ((*other).pathname_).push(0)
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_36(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path_iterator);
    let b = (b.as_ptr() as *const std_filesystem_path_iterator);
    return (((*a).path_) == ((*b).path_)) && (((*a).position_) == ((*b).position_));
}
pub unsafe fn operator_ne_37(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = (a.as_ptr() as *const std_filesystem_path_iterator);
    let b = (b.as_ptr() as *const std_filesystem_path_iterator);
    return !({
        let _a: *const std_filesystem_path_iterator = a;
        operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_path_iterator {
    path_: *const std_filesystem_path,
    position_: usize,
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).path_).write(std::ptr::null());
        (&raw mut (*this).position_).write(0_usize);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut p: *const std_filesystem_path,
        mut position: usize,
    ) {
        (&raw mut (*this).path_).write(p);
        (&raw mut (*this).position_).write(position);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = (this.as_ptr() as *const std_filesystem_path_iterator);
        return LvalueRef::bind(&(*this).element_);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const std_filesystem_path {
        let this = (this.as_ptr() as *const std_filesystem_path_iterator);
        return (&(*this).element_ as *const std_filesystem_path);
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = (this.as_ptr() as *mut std_filesystem_path_iterator);
        let s: *const Vec<libc::c_char> =
            ((std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>);
        let size: usize = ((*s).len() - 1);
        if (((*this).position_) < (size))
            && (((&(*s))[((*this).position_)] as i32) != (('/' as libc::c_char) as i32))
        {
            (*this).position_ = (*s).find_chars(&[('/' as libc::c_char)], ((*this).position_));
            if (((*this).position_) == (usize::MAX)) {
                (*this).position_ = (size).wrapping_add(1_usize);
            } else {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this),
                    LvalueRef::bind(s),
                );
            }
        } else if (((*this).position_) < (size)) {
            std_filesystem_path_iterator::skip_separators(
                LvalueRef::bind(this),
                LvalueRef::bind(s),
            );
            if (((*this).position_) == (size)) {
                (*this).position_ = (size).wrapping_add(1_usize);
            }
        } else {
            (*this).position_ = (size).wrapping_add(1_usize);
        }
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = (this.as_ptr() as *mut std_filesystem_path_iterator);
        let mut old: std_filesystem_path_iterator = (*this).clone();
        let _dtor_old = DestroyGuard::new(&raw mut old);
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
        std_filesystem_path_iterator::constructor_5(__return, RvalueRef::bind(&mut old));
        return;
    }
    pub unsafe fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = (this.as_ptr() as *mut std_filesystem_path_iterator);
        let s: *const Vec<libc::c_char> =
            ((std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>);
        let mut end: usize = (*this).position_;
        if ((end) > ((*s).len() - 1)) {
            end = ((*s).len() - 1);
            if (((&(*s))[((end).wrapping_sub(1_usize))] as i32) == (('/' as libc::c_char) as i32))
                && (std_filesystem_path::has_relative_path(LvalueRef::bind(
                    &raw const (*(*this).path_),
                )))
            {
                (*this).position_ = end;
                std_filesystem_path_iterator::load(LvalueRef::bind(this));
                return LvalueRef::bind(&mut (*this));
            }
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[((end).wrapping_sub(1_usize))] as i32) == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[((end).wrapping_sub(1_usize))] as i32) != (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        (*this).position_ = end;
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = (this.as_ptr() as *mut std_filesystem_path_iterator);
        let mut old: std_filesystem_path_iterator = (*this).clone();
        let _dtor_old = DestroyGuard::new(&raw mut old);
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(&raw mut (*this)));
        std_filesystem_path_iterator::constructor_5(__return, RvalueRef::bind(&mut old));
        return;
    }
    unsafe fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = (this.as_ptr() as *mut std_filesystem_path_iterator);
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        'loop_: while (((*this).position_) < ((*s).len() - 1))
            && (((&(*s))[((*this).position_)] as i32) == (('/' as libc::c_char) as i32))
        {
            (*this).position_.prefix_inc();
        }
    }
    unsafe fn load(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_filesystem_path_iterator);
        let s: *const Vec<libc::c_char> =
            ((std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>);
        if (((*this).position_) >= ((*s).len() - 1)) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).element_));
        } else if (((&(*s))[((*this).position_)] as i32) == (('/' as libc::c_char) as i32)) {
            std_filesystem_path::operator_assign_15(
                LvalueRef::bind(&raw mut (*this).element_),
                c"/".as_ptr(),
            );
        } else {
            let mut end: usize = (*s).find_chars(&[('/' as libc::c_char)], ((*this).position_));
            if ((end) == (usize::MAX)) {
                end = ((*s).len() - 1);
            }
            {
                temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_22 = {
                            let mut __tmp_23 = { (*this).position_ };
                            let __range = (__tmp_23)
                                ..::std::cmp::min(
                                    (__tmp_23)
                                        .saturating_add(((end).wrapping_sub((*this).position_))),
                                    (*s).len() - 1,
                                );
                            let mut __tmp1 = (&(*s))[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    );
                    std_filesystem_path::operator_assign_13(
                        LvalueRef::bind(&raw mut (*this).element_),
                        RvalueRef::bind(&mut __tmp_22),
                    )
                })
            };
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = (_a0.as_ptr() as *mut std_filesystem_path_iterator);
        (&raw mut (*this).path_).write((*_a0).path_);
        (&raw mut (*this).position_).write((*_a0).position_);
        std_filesystem_path::constructor_3(
            &raw mut (*this).element_,
            RvalueRef::bind(&mut (*_a0).element_),
        );
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            (if std_filesystem_path::empty(LvalueRef::bind(this)) {
                1
            } else {
                0
            } as usize),
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            (((*this).pathname_).len() - 1).wrapping_add(1_usize),
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn compare_45(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let p = (p.as_ptr() as *const std_filesystem_path);
        if ((std_filesystem_path::has_root_directory(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::has_root_directory(LvalueRef::bind(&raw const (*p))) as i32))
        {
            return if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
                1
            } else {
                -1_i32
            };
        }
        object!(a, (std_filesystem_path_iterator), |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, (std_filesystem_path_iterator), |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), b)
        });
        object!(a_end, (std_filesystem_path_iterator), |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, (std_filesystem_path_iterator), |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            let order: i32 = (*((std_filesystem_path::native(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            )))
            .as_ptr() as *const Vec<libc::c_char>))
                .compare_chars(
                    (*((std_filesystem_path::native(LvalueRef::bind(
                        &raw const (*std_filesystem_path_iterator::operator_arrow(
                            LvalueRef::bind(&raw const b),
                        )),
                    )))
                    .as_ptr() as *const Vec<libc::c_char>))
                        .chars(),
                ) as i32;
            if ((order) != (0)) {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        return if ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) {
            1
        } else {
            if ({
                let _a: *const std_filesystem_path_iterator = &b;
                operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
            }) {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_normal(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
    ) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        if std_filesystem_path::empty(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        let absolute: bool = std_filesystem_path::has_root_directory(LvalueRef::bind(this));
        object!(names, (CxxVector<Vec<libc::c_char>>), |names| {
            Constructor::construct((names), ())
        });
        let mut is_directory: bool = false;
        {
            object!(it, (std_filesystem_path_iterator), |it| {
                std_filesystem_path::begin(LvalueRef::bind(this), it)
            });
            'loop_: while {
                temporary!(__tmp_24: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                ({
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_24,
                        std_filesystem_path::end(LvalueRef::bind(this), &raw mut __tmp_24,)
                    );
                    operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_24))
                })
            } {
                'for_body: {
                    let name: *const Vec<libc::c_char> =
                        ((std_filesystem_path::native(LvalueRef::bind(
                            &raw const (*std_filesystem_path_iterator::operator_arrow(
                                LvalueRef::bind(&raw const it),
                            )),
                        )))
                        .as_ptr() as *const Vec<libc::c_char>);
                    if (*name) == {
                        std::slice::from_raw_parts(
                            (c"/".as_ptr()),
                            (0..).take_while(|&i| *(c"/".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        break 'for_body;
                    }
                    if ((*name).len() <= 1)
                        || ((*name) == {
                            std::slice::from_raw_parts(
                                (c".".as_ptr()),
                                (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        is_directory = true;
                    } else if (*name) != {
                        std::slice::from_raw_parts(
                            (c"..".as_ptr()),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    } else if (!((names).empty()))
                        && ((*(names).back()) != {
                            std::slice::from_raw_parts(
                                (c"..".as_ptr()),
                                (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        CxxVector::pop_back((&mut names).bind_lvalue());
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
            }
        }
        let mut result: Vec<libc::c_char> = {
            let mut __tmp_25 = {
                if absolute {
                    c"/".as_ptr()
                } else {
                    c"".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                (__tmp_25),
                (0..).take_while(|&i| *(__tmp_25).add(i) != 0).count() + 1,
            )
            .to_vec()
        };
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((names).size())) {
                'for_body: {
                    if ((i) > (0_usize)) {
                        {
                            (result).pop();
                            (result).push(('/' as libc::c_char));
                            (result).push(0)
                        };
                    }
                    {
                        (result).append_chars((*(names).element((i))).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && ((*(names).back()) != {
                std::slice::from_raw_parts(
                    (c"..".as_ptr()),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        {
            {
                (result).pop();
                (result).push(('/' as libc::c_char));
                (result).push(0)
            };
        }
        if (result).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return,
                LvalueRef::bind(&result),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = (this.as_ptr() as *const std_filesystem_path);
        let base = (base.as_ptr() as *const std_filesystem_path);
        if ((std_filesystem_path::is_absolute(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*base))) as i32))
        {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        object!(a, (std_filesystem_path_iterator), |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, (std_filesystem_path_iterator), |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*base)), b)
        });
        object!(a_end, (std_filesystem_path_iterator), |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, (std_filesystem_path_iterator), |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*base)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) && ({
            let _a: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const a)))
                    .as_ptr() as *const std_filesystem_path));
            let _b: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const b)))
                    .as_ptr() as *const std_filesystem_path));
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            'for_body: {
                if (*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    == {
                        std::slice::from_raw_parts(
                            (c"..".as_ptr()),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                {
                    depth.prefix_dec();
                } else if (!(std_filesystem_path::empty(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))) && ((*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    != {
                        std::slice::from_raw_parts(
                            (c".".as_ptr()),
                            (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    })
                {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ((depth) == (0))
            && (({
                let _a: *const std_filesystem_path_iterator = &a;
                operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            }) || (std_filesystem_path::empty(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            ))))
        {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        object!(result, std_filesystem_path::constructor_1());
        if ((depth) >= (0)) {
            'loop_: while ((depth) > (0)) {
                'for_body: {
                    {
                        temporary!(__tmp_26: std_filesystem_path = ZeroInitialization::zero_init());
                        ({
                            temporary!(
                                __tmp_26,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_26,
                                    c"..".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind(&raw mut result),
                                LvalueRef::bind(&mut __tmp_26),
                            )
                        })
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while ({
                let _a: *const std_filesystem_path_iterator = &a;
                operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            }) {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind(&raw mut result),
                        LvalueRef::bind(
                            &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                &raw const a,
                            )))
                            .as_ptr()
                                as *const std_filesystem_path)),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            }
        }
        std_filesystem_path::constructor_3(__return, RvalueRef::bind(&mut result));
        return;
    }
}
pub unsafe fn swap_38(a: LvalueRef<std_filesystem_path>, b: LvalueRef<std_filesystem_path>) {
    let a = (a.as_ptr() as *mut std_filesystem_path);
    let b = (b.as_ptr() as *mut std_filesystem_path);
    std_filesystem_path::swap(LvalueRef::bind(&raw mut (*a)), LvalueRef::bind(b));
}
pub unsafe fn hash_value_0(p: LvalueRef<Const<std_filesystem_path>>) -> usize {
    let p = (p.as_ptr() as *const std_filesystem_path);
    let mut seed: usize = 0_usize;
    {
        object!(it, (std_filesystem_path_iterator), |it| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), it)
        });
        'loop_: while {
            temporary!(__tmp_27: std_filesystem_path_iterator = ZeroInitialization::zero_init());
            ({
                let _a: *const std_filesystem_path_iterator = &it;
                temporary!(
                    __tmp_27,
                    std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), &raw mut __tmp_27,)
                );
                operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_27))
            })
        } {
            'for_body: {
                seed ^= (((StringHash::hash(
                    (&(*((std_filesystem_path::native(LvalueRef::bind(
                        &raw const (*std_filesystem_path_iterator::operator_arrow(
                            LvalueRef::bind(&raw const it),
                        )),
                    )))
                    .as_ptr() as *const Vec<libc::c_char>))),
                ))
                .wrapping_add(2654435769_usize))
                .wrapping_add(((seed) << (6))))
                .wrapping_add(((seed) >> (2)));
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
        }
    }
    return seed;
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
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = (args.as_ptr() as *const std_filesystem_path);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<std_filesystem_path>) {
        let args = (args.as_ptr() as *mut std_filesystem_path);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std_filesystem_path::constructor_3(&raw mut (*this).value, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tree_node_std_filesystem_path_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: std_filesystem_path,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_filesystem_path_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_filesystem_path_,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_filesystem_path_> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ {
        (derived_ptr!(__p, std___cpp2rust_tree_node_std_filesystem_path_, __base)
            as *mut std___cpp2rust_tree_node_std_filesystem_path_)
    }
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_filesystem_path_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_filesystem_path_);
        (&raw mut (*this).__base).write((*_a0).__base);
        std_filesystem_path::constructor_3(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_39(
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
pub unsafe fn __cpp2rust_tree_previous_40(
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
pub unsafe fn __cpp2rust_tree_replace_41(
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
pub unsafe fn __cpp2rust_tree_rotate_left_42(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_41(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_43(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_41(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_44(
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
                __cpp2rust_tree_rotate_left_42(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_43(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_43(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_42(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_filesystem_path__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_filesystem_path_,
                __base
            ) as *mut std___cpp2rust_tree_node_std_filesystem_path_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_filesystem_path__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_filesystem_path__true_);
        (*this).__link_ = __cpp2rust_tree_next_39((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_filesystem_path__true_);
        let mut old: std___cpp2rust_tree_iterator_std_filesystem_path__true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_39((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_45(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_filesystem_path__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_filesystem_path__true_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_filesystem_path_,
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<std_filesystem_path> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_filesystem_path_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const std_filesystem_path  = (( * values ) ).begin() ; let _last: *const std_filesystem_path  = (( * values ) ).end() ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_42_const_class_std_filesystem_path_ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_10 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_filesystem_path >>, ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let key = (key.as_ptr() as *const std_filesystem_path ); return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__lower_bound_79_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); __cpp2rust_delete_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_28: std___cpp2rust_tree_iterator_std_filesystem_path__true_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_filesystem_path__true_  = & position ; temporary!(__tmp_28 = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_28 ) , ) } ) } { 'for_body: { ( { let _hint: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_filesystem_path_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_75_class_std_filesystem_path ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const std_filesystem_path ) )  as *mut std_filesystem_path) ) ) , ) ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
} std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_filesystem_path_, __base) as *const std___cpp2rust_tree_node_std_filesystem_path_ ) ) . value ) , ) ).as_ptr() as *const std_filesystem_path ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let key = (key.as_ptr() as *const std_filesystem_path ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_40 ( parent , ) ;
} return if std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_44 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_filesystem_path__true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_filesystem_path ) ) , ) ;
;
;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , mut node : *mut std___cpp2rust_tree_node_std_filesystem_path_ , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); { return { temporary!(__tmp_29: (std___cpp2rust_tree_iterator_std_filesystem_path__true_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_29, std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_29 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_filesystem_path_, __base) as *mut std___cpp2rust_tree_node_std_filesystem_path_ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_75_const_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_filesystem_path_, __base) as *const std___cpp2rust_tree_node_std_filesystem_path_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_class_std_filesystem_path_ptr_0 ( this: LvalueRef<Self> , mut first : *const std_filesystem_path , mut last : *const std_filesystem_path , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); 'loop_: while ( ( first ) != ( last ) ) { ( { let _hint: std___cpp2rust_tree_iterator_std_filesystem_path__true_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_filesystem_path_  = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_75_const_class_std_filesystem_path_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let args = (args.as_ptr() as *const std_filesystem_path ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> *mut std___cpp2rust_tree_node_std_filesystem_path_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let args = (args.as_ptr() as *mut std_filesystem_path ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let key = (key.as_ptr() as *const std_filesystem_path ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_filesystem_path ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_14 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<std_filesystem_path>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<std_filesystem_path>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<std_filesystem_path>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<std_filesystem_path>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ { pub __base : std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl Upcast<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_> for std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ { unsafe fn upcast(__p: *mut std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ ) -> *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ) } }
impl Downcast<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__> for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ ) -> *mut std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__  { (derived_ptr!(__p, std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__, __base) as *mut std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ ) } }
impl
    std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__
{
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ );
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ );
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<std_filesystem_path>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<std_filesystem_path>);
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { pub __base : std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl Upcast<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_> for std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { unsafe fn upcast(__p: *mut std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ ) -> *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ) } }
impl Downcast<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__> for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ ) -> *mut std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__  { (derived_ptr!(__p, std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__, __base) as *mut std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ ) } }
impl std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_filesystem_path_ >>, __a3: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, __a4: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<std_filesystem_path> ); let __a2 = (__a2.as_ptr() as *const std_hash_std_filesystem_path_ ); let __a3 = (__a3.as_ptr() as *const std_equal_to_std_filesystem_path_ ); let __a4 = (__a4.as_ptr() as *const CxxAllocator<std_filesystem_path> ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
} }
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_31: [ *const libc::c_char ; 32] = ZeroInitialization::zero_init());
        temporary!(__tmp_30: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_30 = CxxInitializerList::new(
                (temporary!(
                    __tmp_31 = [
                        c"".as_ptr(),
                        c"/".as_ptr(),
                        c"a".as_ptr(),
                        c"/a".as_ptr(),
                        c"a/".as_ptr(),
                        c"a/b".as_ptr(),
                        c"/a/b/c.txt".as_ptr(),
                        c"a//b".as_ptr(),
                        c"//a//b//".as_ptr(),
                        c"..".as_ptr(),
                        c".".as_ptr(),
                        c"a/..".as_ptr(),
                        c"a/../".as_ptr(),
                        c"a/./b/../c".as_ptr(),
                        c"../a".as_ptr(),
                        c"../../a/b/..".as_ptr(),
                        c"/..".as_ptr(),
                        c"/../a".as_ptr(),
                        c"./".as_ptr(),
                        c"./a".as_ptr(),
                        c"a/b/../..".as_ptr(),
                        c"a/b/../../..".as_ptr(),
                        c".bashrc".as_ptr(),
                        c"a.".as_ptr(),
                        c"a.b.c".as_ptr(),
                        c"..a".as_ptr(),
                        c"dir.d/file".as_ptr(),
                        c"dir/.hidden.txt".as_ptr(),
                        c"a/b/.".as_ptr(),
                        c"/a/b/../".as_ptr(),
                        c"a/../..".as_ptr(),
                        c"../".as_ptr(),
                    ]
                ) as *const *const libc::c_char),
                32
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = (*__begin1);
            object!(
                p,
                std_filesystem_path::constructor_7(s, std_filesystem_path_format_auto_format)
            );
            {
                temporary!(__tmp_48: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_49: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_50: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_51: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_52: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_53: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_54: std_filesystem_path = ZeroInitialization::zero_init());
                match (
                    (match ((match ((match ((match ((match ((match ((match ((match (((({
                        let _os: *mut Stream = &mut (*match (((({
                            let _os: *mut Stream = &mut (*match (((({
                                let _os: *mut Stream = &mut (*match (((({
                                    let _os: *mut Stream = &mut (*match (((({
                                        let _os: *mut Stream = &mut (*match (((({
                                            let _os: *mut Stream = &mut (*match (((({
                                                let _os: *mut Stream = &mut (*match (({
                                                    {
                                                        (*libcc2rs::cout_unsafe())
                                                            .put(('[' as libc::c_char));
                                                    };
                                                    {
                                                        (*libcc2rs::cout_unsafe()).put_str(
                                                            ::std::ffi::CStr::from_ptr(
                                                                (s) as *const libc::c_char,
                                                            )
                                                            .to_bytes(),
                                                        );
                                                        &raw mut (*libcc2rs::cout_unsafe())
                                                    }
                                                }
                                                    as *mut Stream),)
                                                {
                                                    (__tmp_47,) => {
                                                        (*__tmp_47).put_str(
                                                            ::std::ffi::CStr::from_ptr(
                                                                (c"] root=".as_ptr())
                                                                    as *const libc::c_char,
                                                            )
                                                            .to_bytes(),
                                                        );
                                                        &mut (*__tmp_47)
                                                    }
                                                });
                                                temporary!(
                                                    __tmp_48,
                                                    std_filesystem_path::root_path(
                                                        LvalueRef::bind(&raw const p),
                                                        &raw mut __tmp_48,
                                                    )
                                                );
                                                operator_shl_31(
                                                    LvalueRef::bind(_os),
                                                    LvalueRef::bind(&mut __tmp_48),
                                                )
                                            })
                                            .as_ptr()
                                                as *mut Stream)
                                                as *mut Stream),)
                                            {
                                                (__tmp_46,) => {
                                                    (*__tmp_46).put_str(
                                                        ::std::ffi::CStr::from_ptr(
                                                            (c" rel=".as_ptr())
                                                                as *const libc::c_char,
                                                        )
                                                        .to_bytes(),
                                                    );
                                                    &mut (*__tmp_46)
                                                }
                                            });
                                            temporary!(
                                                __tmp_49,
                                                std_filesystem_path::relative_path(
                                                    LvalueRef::bind(&raw const p),
                                                    &raw mut __tmp_49,
                                                )
                                            );
                                            operator_shl_31(
                                                LvalueRef::bind(_os),
                                                LvalueRef::bind(&mut __tmp_49),
                                            )
                                        })
                                        .as_ptr()
                                            as *mut Stream)
                                            as *mut Stream),)
                                        {
                                            (__tmp_45,) => {
                                                (*__tmp_45).put_str(
                                                    ::std::ffi::CStr::from_ptr(
                                                        (c" parent=".as_ptr())
                                                            as *const libc::c_char,
                                                    )
                                                    .to_bytes(),
                                                );
                                                &mut (*__tmp_45)
                                            }
                                        });
                                        temporary!(
                                            __tmp_50,
                                            std_filesystem_path::parent_path(
                                                LvalueRef::bind(&raw const p),
                                                &raw mut __tmp_50,
                                            )
                                        );
                                        operator_shl_31(
                                            LvalueRef::bind(_os),
                                            LvalueRef::bind(&mut __tmp_50),
                                        )
                                    })
                                    .as_ptr()
                                        as *mut Stream)
                                        as *mut Stream),)
                                    {
                                        (__tmp_44,) => {
                                            (*__tmp_44).put_str(
                                                ::std::ffi::CStr::from_ptr(
                                                    (c" name=".as_ptr()) as *const libc::c_char,
                                                )
                                                .to_bytes(),
                                            );
                                            &mut (*__tmp_44)
                                        }
                                    });
                                    temporary!(
                                        __tmp_51,
                                        std_filesystem_path::filename(
                                            LvalueRef::bind(&raw const p),
                                            &raw mut __tmp_51,
                                        )
                                    );
                                    operator_shl_31(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_51),
                                    )
                                })
                                .as_ptr()
                                    as *mut Stream)
                                    as *mut Stream),)
                                {
                                    (__tmp_43,) => {
                                        (*__tmp_43).put_str(
                                            ::std::ffi::CStr::from_ptr(
                                                (c" stem=".as_ptr()) as *const libc::c_char,
                                            )
                                            .to_bytes(),
                                        );
                                        &mut (*__tmp_43)
                                    }
                                });
                                temporary!(
                                    __tmp_52,
                                    std_filesystem_path::stem(
                                        LvalueRef::bind(&raw const p),
                                        &raw mut __tmp_52,
                                    )
                                );
                                operator_shl_31(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(&mut __tmp_52),
                                )
                            })
                            .as_ptr()
                                as *mut Stream)
                                as *mut Stream),)
                            {
                                (__tmp_42,) => {
                                    (*__tmp_42).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c" ext=".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &mut (*__tmp_42)
                                }
                            });
                            temporary!(
                                __tmp_53,
                                std_filesystem_path::extension(
                                    LvalueRef::bind(&raw const p),
                                    &raw mut __tmp_53,
                                )
                            );
                            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_53))
                        })
                        .as_ptr()
                            as *mut Stream)
                            as *mut Stream),)
                        {
                            (__tmp_41,) => {
                                (*__tmp_41).put_str(
                                    ::std::ffi::CStr::from_ptr(
                                        (c" norm=".as_ptr()) as *const libc::c_char,
                                    )
                                    .to_bytes(),
                                );
                                &mut (*__tmp_41)
                            }
                        });
                        temporary!(
                            __tmp_54,
                            std_filesystem_path::lexically_normal(
                                LvalueRef::bind(&raw const p),
                                &raw mut __tmp_54,
                            )
                        );
                        operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_54))
                    })
                    .as_ptr()
                        as *mut Stream)
                        as *mut Stream),)
                    {
                        (__tmp_40,) => {
                            (*__tmp_40).put((' ' as libc::c_char));
                            &raw mut (*__tmp_40)
                        }
                    }
                        as *mut Stream),)
                    {
                        (__tmp_39,) => {
                            (*__tmp_39).put(
                                (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const p))),
                            );
                            &raw mut (*__tmp_39)
                        }
                    }
                        as *mut Stream),)
                    {
                        (__tmp_38,) => {
                            (*__tmp_38).put(
                                (std_filesystem_path::has_root_directory(LvalueRef::bind(
                                    &raw const p,
                                ))),
                            );
                            &raw mut (*__tmp_38)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_37,) => {
                            (*__tmp_37).put(
                                (std_filesystem_path::has_relative_path(LvalueRef::bind(
                                    &raw const p,
                                ))),
                            );
                            &raw mut (*__tmp_37)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_36,) => {
                            (*__tmp_36).put(
                                (std_filesystem_path::has_parent_path(LvalueRef::bind(
                                    &raw const p,
                                ))),
                            );
                            &raw mut (*__tmp_36)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_35,) => {
                            (*__tmp_35).put(
                                (std_filesystem_path::has_filename(LvalueRef::bind(&raw const p))),
                            );
                            &raw mut (*__tmp_35)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_34,) => {
                            (*__tmp_34).put(
                                (std_filesystem_path::has_stem(LvalueRef::bind(&raw const p))),
                            );
                            &raw mut (*__tmp_34)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_33,) => {
                            (*__tmp_33).put(
                                (std_filesystem_path::has_extension(LvalueRef::bind(&raw const p))),
                            );
                            &raw mut (*__tmp_33)
                        }
                    } as *mut Stream),
                ) {
                    (__tmp_32,) => {
                        (*__tmp_32).put_str(
                            ::std::ffi::CStr::from_ptr((c" {".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    }
                }
            };
            {
                object!(__begin2, (std_filesystem_path_iterator), |__begin2| {
                    std_filesystem_path::begin(LvalueRef::bind(&raw const p), __begin2)
                });
                object!(__end2, (std_filesystem_path_iterator), |__end2| {
                    std_filesystem_path::end(LvalueRef::bind(&raw const p), __end2)
                });
                'loop_: while ({
                    let _a: *const std_filesystem_path_iterator = &__begin2;
                    operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&__end2))
                }) {
                    'for_body: {
                        let e: *const std_filesystem_path =
                            &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                &raw const __begin2,
                            )))
                            .as_ptr()
                                as *const std_filesystem_path));
                        {
                            temporary!(__tmp_55: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            {
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                        (&(*temporary!(
                                            __tmp_55,
                                            std_filesystem_path::string(
                                                LvalueRef::bind(&raw const (*e)),
                                                &raw mut __tmp_55,
                                            )
                                        ))),
                                    ));
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
                                }
                            }
                        };
                    }
                    std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(
                        &raw mut __begin2,
                    ));
                }
            }
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"}".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            object!(it, (std_filesystem_path_iterator), |it| {
                std_filesystem_path::end(LvalueRef::bind(&raw const p), it)
            });
            'loop_: while {
                temporary!(__tmp_56: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                ({
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_56,
                        std_filesystem_path::begin(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_56,
                        )
                    );
                    operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_56))
                })
            } {
                std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(&raw mut it));
                {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                            (&(*((std_filesystem_path::native(LvalueRef::bind(
                                &raw const (*std_filesystem_path_iterator::operator_arrow(
                                    LvalueRef::bind(&raw const it),
                                )),
                            )))
                            .as_ptr()
                                as *const Vec<libc::c_char>))),
                        ));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((';' as libc::c_char));
                    }
                };
            }
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            };
        }
    }
    let mut all: [*const libc::c_char; 8] = [
        c"".as_ptr(),
        c"/".as_ptr(),
        c"a".as_ptr(),
        c"a/".as_ptr(),
        c"/b".as_ptr(),
        c"b/c".as_ptr(),
        c"../x".as_ptr(),
        c".".as_ptr(),
    ];
    {
        let mut __begin1: *mut *const libc::c_char = all.as_mut_ptr();
        let mut __end1: *mut *const libc::c_char = all.as_mut_ptr().offset((8_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut a: *const libc::c_char = (*__begin1);
            {
                let mut __begin2: *mut *const libc::c_char = all.as_mut_ptr();
                let mut __end2: *mut *const libc::c_char =
                    all.as_mut_ptr().offset((8_i64) as isize);
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut b: *const libc::c_char = (*__begin2);
                    object!(
                        x,
                        std_filesystem_path::constructor_7(
                            a,
                            std_filesystem_path_format_auto_format
                        )
                    );
                    object!(
                        y,
                        std_filesystem_path::constructor_7(
                            b,
                            std_filesystem_path_format_auto_format
                        )
                    );
                    {
                        temporary!(__tmp_61: std_filesystem_path = ZeroInitialization::zero_init());
                        temporary!(__tmp_62: std_filesystem_path = ZeroInitialization::zero_init());
                        temporary!(__tmp_63: std_filesystem_path = ZeroInitialization::zero_init());
                        match (((({
                            let _os: *mut Stream = &mut (*(({
                                let _os: *mut Stream = &mut (*match ((match ((match (((({
                                    let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                                    temporary!(
                                        __tmp_61,
                                        ({
                                            let _a: *const std_filesystem_path = &x;
                                            operator_div_26(
                                                &raw mut __tmp_61,
                                                LvalueRef::bind(_a),
                                                LvalueRef::bind(&y),
                                            )
                                        })
                                    );
                                    operator_shl_31(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_61),
                                    )
                                })
                                .as_ptr()
                                    as *mut Stream)
                                    as *mut Stream),)
                                {
                                    (__tmp_60,) => {
                                        (*__tmp_60).put(
                                            ((std_filesystem_path::compare_45(
                                                LvalueRef::bind(&raw const x),
                                                LvalueRef::bind(&y),
                                            )) < (0)),
                                        );
                                        &raw mut (*__tmp_60)
                                    }
                                }
                                    as *mut Stream),)
                                {
                                    (__tmp_59,) => {
                                        (*__tmp_59).put(
                                            ({
                                                let _a: *const std_filesystem_path = &x;
                                                operator_eq_1(
                                                    LvalueRef::bind(_a),
                                                    LvalueRef::bind(&y),
                                                )
                                            }),
                                        );
                                        &raw mut (*__tmp_59)
                                    }
                                }
                                    as *mut Stream),)
                                {
                                    (__tmp_58,) => {
                                        (*__tmp_58).put(
                                            ({
                                                let _a: *const std_filesystem_path = &x;
                                                operator_lt_2(
                                                    LvalueRef::bind(_a),
                                                    LvalueRef::bind(&y),
                                                )
                                            }),
                                        );
                                        &mut (*__tmp_58)
                                    }
                                });
                                temporary!(
                                    __tmp_62,
                                    std_filesystem_path::lexically_relative(
                                        LvalueRef::bind(&raw const x),
                                        &raw mut __tmp_62,
                                        LvalueRef::bind(&y),
                                    )
                                );
                                operator_shl_31(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(&mut __tmp_62),
                                )
                            })
                            .as_ptr()
                                as *mut Stream));
                            temporary!(
                                __tmp_63,
                                std_filesystem_path::lexically_proximate(
                                    LvalueRef::bind(&raw const x),
                                    &raw mut __tmp_63,
                                    LvalueRef::bind(&y),
                                )
                            );
                            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_63))
                        })
                        .as_ptr() as *mut Stream) as *mut Stream),)
                        {
                            (__tmp_57,) => {
                                (*__tmp_57).put((' ' as libc::c_char));
                            }
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                    };
                }
            }
        }
    }
    object!(
        p,
        std_filesystem_path::constructor_7(
            c"/usr/lib/foo.tar.gz".as_ptr(),
            std_filesystem_path_format_auto_format
        )
    );
    {
        temporary!(__tmp_65: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_66: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_68: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_69: std_filesystem_path = ZeroInitialization::zero_init());
        match (((({
            let _os: *mut Stream = &mut (*(({
                let _os: *mut Stream = &mut (*(({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream = &mut (*(({
                            let _os: *mut Stream = &mut (*(({
                                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                                operator_shl_31(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(
                                        (({
                                            temporary!(
                                                __tmp_65,
                                                std_filesystem_path::constructor_7(
                                                    &raw mut __tmp_65,
                                                    c".xz".as_ptr(),
                                                    std_filesystem_path_format_auto_format
                                                )
                                            );
                                            std_filesystem_path::replace_extension(
                                                LvalueRef::bind(&raw mut p),
                                                LvalueRef::bind(&mut __tmp_65),
                                            )
                                        })
                                        .as_ptr()
                                            as *mut std_filesystem_path),
                                    ),
                                )
                            })
                            .as_ptr()
                                as *mut Stream));
                            let _p: *const std_filesystem_path = (({
                                temporary!(
                                    __tmp_66,
                                    std_filesystem_path::constructor_7(
                                        &raw mut __tmp_66,
                                        c"zip".as_ptr(),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                std_filesystem_path::replace_extension(
                                    LvalueRef::bind(&raw mut p),
                                    LvalueRef::bind(&mut __tmp_66),
                                )
                            })
                            .as_ptr()
                                as *mut std_filesystem_path);
                            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(_p))
                        })
                        .as_ptr()
                            as *mut Stream));
                        let _p: *const std_filesystem_path = (({
                            temporary!(
                                __tmp_67,
                                std_filesystem_path::constructor_1(&raw mut __tmp_67)
                            );
                            std_filesystem_path::replace_extension(
                                LvalueRef::bind(&raw mut p),
                                LvalueRef::bind(&mut __tmp_67),
                            )
                        })
                        .as_ptr()
                            as *mut std_filesystem_path);
                        operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path = (({
                        temporary!(
                            __tmp_68,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_68,
                                c"bar".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_filesystem_path::replace_filename(
                            LvalueRef::bind(&raw mut p),
                            LvalueRef::bind(&mut __tmp_68),
                        )
                    })
                    .as_ptr()
                        as *mut std_filesystem_path);
                    operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream));
                let _p: *const std_filesystem_path =
                    ((std_filesystem_path::remove_filename(LvalueRef::bind(&raw mut p))).as_ptr()
                        as *mut std_filesystem_path);
                operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(_p))
            })
            .as_ptr() as *mut Stream));
            let _p: *const std_filesystem_path = (({
                temporary!(
                    __tmp_69,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_69,
                        c"z".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::replace_filename(
                    LvalueRef::bind(&raw mut p),
                    LvalueRef::bind(&mut __tmp_69),
                )
            })
            .as_ptr()
                as *mut std_filesystem_path);
            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(_p))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_64,) => {
                (*__tmp_64).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_70: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_71: std_filesystem_path = ZeroInitialization::zero_init());
        std_filesystem_path::operator_add_assign_27(
            LvalueRef::bind(
                &raw mut (*(({
                    let __object = &raw mut (*(({
                        temporary!(
                            __tmp_70,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_70,
                                c"x".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_filesystem_path::append(
                            LvalueRef::bind(&raw mut p),
                            LvalueRef::bind(&mut __tmp_70),
                        )
                    })
                    .as_ptr()
                        as *mut std_filesystem_path));
                    temporary!(
                        __tmp_71,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_71,
                            c".c".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    std_filesystem_path::concat(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut __tmp_71),
                    )
                })
                .as_ptr() as *mut std_filesystem_path)),
            ),
            ('c' as libc::c_char),
        )
    };
    {
        temporary!(__tmp_73: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_filesystem_path = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_72,
                std_filesystem_path::constructor_4(
                    &raw mut __tmp_72,
                    RvalueRef::bind(temporary!(
                        __tmp_73 = std::slice::from_raw_parts(
                            (c"y".as_ptr()),
                            (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut p),
                LvalueRef::bind(&mut __tmp_72),
            )
        })
    };
    std_filesystem_path::operator_add_assign_25(LvalueRef::bind(&raw mut p), {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut __v,
            c"zz".as_ptr(),
        );
        __v
    });
    {
        temporary!(__tmp_76: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ((match (((({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&p))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_75,) => {
                (*__tmp_75).put(
                    (((*temporary!(
                        __tmp_76,
                        std_filesystem_path::string(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_76,
                        )
                    ))
                    .len()
                        - 1) as u64),
                );
                &raw mut (*__tmp_75)
            }
        } as *mut Stream),)
        {
            (__tmp_74,) => {
                (*__tmp_74).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_78: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_79: std_filesystem_path = ZeroInitialization::zero_init());
        match (((({
            let _os: *mut Stream = &mut (*(({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                temporary!(
                    __tmp_78,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_78,
                        c"a\"b\\c".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_78))
            })
            .as_ptr() as *mut Stream));
            temporary!(
                __tmp_79,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_79,
                    c"sp ace".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_79))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_77,) => {
                (*__tmp_77).put(('\n' as libc::c_char));
            }
        }
    };
    object!(set, (std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ ), |set| { temporary!(__tmp_81: [ std_filesystem_path ; 5] = ZeroInitialization::zero_init());temporary!(__tmp_80: CxxInitializerList<std_filesystem_path> = ZeroInitialization::zero_init());std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_11(set, ParameterObject::bind(temporary!(__tmp_80 = CxxInitializerList::new(((temporary!(__tmp_81, { std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_81)[0], c"b" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_81)[1], c"a/b" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_81)[2], c"a" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_81)[3], c"/a" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_81)[4], c"a/b/" .as_ptr() , std_filesystem_path_format_auto_format ) ;
} )  as *const std_filesystem_path )), 5) )) )  });
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind(&raw mut set . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_filesystem_path__true_ = std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(&raw mut set . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_filesystem_path__true_ = &__begin1;
            operator_ne_45(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let q: *const std_filesystem_path =
                    &(*((std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *const std_filesystem_path));
                match (((({
                    let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                    operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(q))
                })
                .as_ptr() as *mut Stream) as *mut Stream),)
                {
                    (__tmp_82,) => {
                        (*__tmp_82).put((' ' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    object!(us, (std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ ), |us| { temporary!(__tmp_84: [ std_filesystem_path ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_83: CxxInitializerList<std_filesystem_path> = ZeroInitialization::zero_init());temporary!(__tmp_85: std_hash_std_filesystem_path_ = ZeroInitialization::zero_init());temporary!(__tmp_86: std_equal_to_std_filesystem_path_ = ZeroInitialization::zero_init());temporary!(__tmp_87: CxxAllocator<std_filesystem_path> = ZeroInitialization::zero_init());std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_13(us, ParameterObject::bind(temporary!(__tmp_83 = CxxInitializerList::new(((temporary!(__tmp_84, { std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_84)[0], c"x" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_84)[1], c"y" .as_ptr() , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(&raw mut (*&raw mut __tmp_84)[2], c"x" .as_ptr() , std_filesystem_path_format_auto_format ) ;
} )  as *const std_filesystem_path )), 3) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_85 = <std_hash_std_filesystem_path_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_86 = <std_equal_to_std_filesystem_path_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_87 = CxxAllocator::zero_init() ) ))  });
    {
        temporary!(__tmp_91: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_92: std_hash_std_filesystem_path_ = ZeroInitialization::zero_init());
        temporary!(__tmp_93: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_94: std_filesystem_path = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_90 = {
                    ( std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::size ( LvalueRef::bind(&raw const us . __base ) , ) as u64 )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_90));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_89,) => {
                    (( * __tmp_89 ) ).put((( ( { temporary!(__tmp_91, std_filesystem_path::constructor_7(&raw mut __tmp_91, c"y" .as_ptr() , std_filesystem_path_format_auto_format ) ); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::count ( LvalueRef::bind(&raw const us . __base ) , LvalueRef ::bind ( & mut __tmp_91 ) , ) } ) as u64 ) ));
                    &raw mut (*__tmp_89)
                }
            } as *mut Stream),)
            {
                (__tmp_88,) => {
                    (*__tmp_88).put(
                        (({
                            temporary!(
                                __tmp_93,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_93,
                                    c"a//b".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_hash_std_filesystem_path_::operator_call(
                                LvalueRef::bind(
                                    &(*(temporary!(
                                        __tmp_92 = <std_hash_std_filesystem_path_>::default()
                                    ))),
                                ),
                                LvalueRef::bind(&mut __tmp_93),
                            )
                        }) == ({
                            temporary!(
                                __tmp_94,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_94,
                                    c"a/b".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            hash_value_0(LvalueRef::bind(&mut __tmp_94))
                        })),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(str, (Vec<libc::c_char>), |str| {
        std_filesystem_path::to_Veclibcc_char(LvalueRef::bind(&raw const p), str)
    });
    let mut cs: *const libc::c_char = std_filesystem_path::c_str(LvalueRef::bind(&raw const p));
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&str)));
            };
            {
                (*libcc2rs::cout_unsafe())
                    .put_str(::std::ffi::CStr::from_ptr((cs) as *const libc::c_char).to_bytes());
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        q,
        std_filesystem_path::constructor_3(RvalueRef::bind(&mut p))
    );
    match (((({
        let _os: *mut Stream =
            &mut (*match ({ std_filesystem_path::empty(LvalueRef::bind(&raw const p)) },) {
                (mut __tmp_96,) => {
                    (*libcc2rs::cout_unsafe()).put((__tmp_96));
                    &mut (*libcc2rs::cout_unsafe())
                }
            });
        operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&q))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_95,) => {
            (*__tmp_95).put(('\n' as libc::c_char));
        }
    };
    swap_38(LvalueRef::bind(&mut p), LvalueRef::bind(&mut q));
    match (((({
        let _os: *mut Stream = &mut (*(({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&p))
        })
        .as_ptr() as *mut Stream));
        operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&q))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_97,) => {
            (*__tmp_97).put(('\n' as libc::c_char));
        }
    };
    let mut is: Stream = {
        temporary!(__tmp_98: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_98 = std::slice::from_raw_parts(
                        (c"\"quoted \\\" name\" plain".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"\"quoted \\\" name\" plain".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_is = DestroyGuard::new(&raw mut is);
    object!(r1, std_filesystem_path::constructor_1());
    object!(r2, std_filesystem_path::constructor_1());
    ({
        let _is: *mut Stream = &mut (*(({
            let _is: *mut Stream = &mut is;
            operator_shr_32(LvalueRef::bind(_is), LvalueRef::bind(&mut r1))
        })
        .as_ptr() as *mut Stream));
        operator_shr_32(LvalueRef::bind(_is), LvalueRef::bind(&mut r2))
    });
    match (((({
        let _os: *mut Stream = &mut (*(({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&r1))
        })
        .as_ptr() as *mut Stream));
        operator_shl_31(LvalueRef::bind(_os), LvalueRef::bind(&r2))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_99,) => {
            (*__tmp_99).put(('\n' as libc::c_char));
        }
    };
    object!(parts, (CxxVector<std_filesystem_path>), |parts| {
        temporary!(__tmp_100: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_101: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        {
            Constructor::construct((parts), ());
            let mut __pos = (*(parts)).end();
            CxxVector::<std_filesystem_path, CxxAllocator<std_filesystem_path>>::insert_iterators(
                (parts).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_100,
                    std_filesystem_path::begin(LvalueRef::bind(&raw const p), &raw mut __tmp_100,)
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_101,
                    std_filesystem_path::end(LvalueRef::bind(&raw const p), &raw mut __tmp_101,)
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_103: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_104: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        {
            match (({
                (*libcc2rs::cout_unsafe()).put((((parts).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_102,) => {
                    (*__tmp_102).put(
                        (({
                            temporary!(
                                __tmp_103,
                                std_filesystem_path::begin(
                                    LvalueRef::bind(&raw const p),
                                    &raw mut __tmp_103,
                                )
                            );
                            temporary!(
                                __tmp_104,
                                std_filesystem_path::end(
                                    LvalueRef::bind(&raw const p),
                                    &raw mut __tmp_104,
                                )
                            );
                            distance_46(
                                ParameterObject::bind(&mut __tmp_103),
                                ParameterObject::bind(&mut __tmp_104),
                            )
                        }) as i64),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_107: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_108: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_110: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_109: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_106 = {
                    ({
                        temporary!(
                            __tmp_107,
                            std_filesystem_path::constructor_8(
                                &raw mut __tmp_107,
                                [119 as i32, 233 as i32, 0 as i32,].as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_108,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_108,
                                c"w\xc3\xa9".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        operator_eq_1(
                            LvalueRef::bind(&mut __tmp_107),
                            LvalueRef::bind(&mut __tmp_108),
                        )
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_106));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_105,) => {
                    (( * __tmp_105 ) ).put((( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(& ( * (temporary!(__tmp_109, std_filesystem_path::wstring ( LvalueRef::bind(& ( * (temporary!(__tmp_110, std_filesystem_path::constructor_7(&raw mut __tmp_110, c"w\xc3\xa9" .as_ptr() , std_filesystem_path_format_auto_format ) ) ) ) ) , &raw mut __tmp_109 , ) ) ) ) ) , ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    if {
        temporary!(__tmp_111: std_filesystem_path = ZeroInitialization::zero_init());
        (std_filesystem_path::has_extension(LvalueRef::bind(&raw const p)))
            && ({
                let _a: *const std_filesystem_path = &p;
                temporary!(
                    __tmp_111,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_111,
                        c"foo".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_ne_27(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_111))
            })
    } {
        libc::puts((c"ok".as_ptr()));
    }
    0
}
pub unsafe fn distance_between_47(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
    mut _a2: InputIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut std_filesystem_path_iterator);
    let last = (last.as_ptr() as *mut std_filesystem_path_iterator);
    let mut n: isize = 0_isize;
    'loop_: while ({
        let _a: *const std_filesystem_path_iterator = first;
        operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(last))
    }) {
        'for_body: {
            n.prefix_inc();
        }
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut (*first)));
    }
    return n;
}
pub unsafe fn distance_46(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
) -> isize {
    let first = (first.as_ptr() as *mut std_filesystem_path_iterator);
    let last = (last.as_ptr() as *mut std_filesystem_path_iterator);
    return {
        temporary!(__tmp_112: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_113: std_filesystem_path_iterator = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_112 = (*first).clone());
            temporary!(__tmp_113 = (*last).clone());
            distance_between_47(
                ParameterObject::bind(&mut __tmp_112),
                ParameterObject::bind(&mut __tmp_113),
                InputIteratorTag,
            )
        })
    };
}
pub unsafe fn basic_string_swap_35(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let other = (other.as_ptr() as *mut Vec<libc::c_char>);
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn basic_string_construct_33(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    let _a1 = (_a1.as_ptr() as *const CxxAllocator<libc::c_char>);
    __return.write(
        std::slice::from_raw_parts(
            (std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))),
            (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_operator_PlusEqual_34(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    return LvalueRef::bind({
        let mut __tmp_114 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_115 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts((__tmp_114), (__tmp_115)).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_20(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_eq_24(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    return ((*a) == (*b));
}
impl Swappable for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_filesystem_path)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_filesystem_path)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_filesystem_path_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_filesystem_path_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_filesystem_path::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Swappable for std_filesystem_path_iterator {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_filesystem_path_iterator {
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const std_filesystem_path)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_5(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        Self::operator_post_inc_6(LvalueRef::bind(&raw mut (*a)), __return, 0);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path_iterator {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path_iterator {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_filesystem_path_iterator::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut npos_22);
    libcc2rs::LazyStatic::get(&raw mut preferred_separator_25);
}
