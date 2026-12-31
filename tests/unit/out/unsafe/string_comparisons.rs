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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { pub unsafe fn constructor_2(this: *mut Self, mut base: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { (&raw mut (*this).base_).write(base ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const Vec<libc::c_char> { let this = (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ ); let mut position : std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ( * this ) . base_ ;
;
;
std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_dec_8 ( LvalueRef::bind(&raw mut position ) , ) ;
return (((std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr()
            as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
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
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object : *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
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
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: u8,
}
impl std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn key(
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const Vec<libc::c_char>);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __node_ : *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub __allocator_ : *mut CxxAllocator<Vec<libc::c_char>> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<Vec<libc::c_char>> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<Vec<libc::c_char>>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub position : std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { position : <std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(std::mem::replace((&mut (*args)), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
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
pub struct std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __link_ = __cpp2rust_tree_next_9 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); let mut old : std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_9 ( ( * this ) . __link_ , ) ;
return old ;
} pub unsafe fn operator_dec_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __link_ = __cpp2rust_tree_previous_10 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { __link_ : std::ptr::null_mut() , } } } }
pub unsafe fn operator_eq_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__link_) == ((*b).__link_));
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_4_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
{ temporary!(__tmp_0: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());( { temporary!(__tmp_0, Constructor::construct((&raw mut __tmp_0), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_1, Constructor::construct((&raw mut __tmp_1), ((last ).bind_lvalue_const(),)) ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::insert_42_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_0) , ParameterObject::bind(& mut __tmp_1) , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn rbegin_24 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & position ; temporary!(__tmp_2 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) } ) ) } { 'for_body: { ( { let _hint: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  as *mut Vec<libc::c_char>) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
} std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); { return { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_3, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_3 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); 'loop_: while NotEqualComparable::is_not_equal((first ).bind_lvalue_const(), (last ).bind_lvalue_const()) { ( { let _hint: std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
PrefixIncrement::prefix_increment((first ).bind_lvalue()).as_ptr() ;
} } unsafe fn __new_75_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_> for std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn upcast(__p: *mut std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) } }
impl Downcast<std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) -> *mut std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  { (derived_ptr!(__p, std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_8(this: *mut Self, __a0: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, __a1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let __a0 = (__a0.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let __a1 = (__a1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_4_1(&raw mut (*this).__base, ParameterObject::bind(__a0) , ParameterObject::bind(__a1) ) ;
} }
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
        temporary!(__tmp_4: [ Vec<libc::c_char> ; 6] = ZeroInitialization::zero_init());
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_4 = [
                        std::slice::from_raw_parts(
                            (c"zeta".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"zeta".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"\xc3\xa9t\xc3\xa9".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"\xc3\xa9t\xc3\xa9".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"alpha".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"alpha".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"a".as_ptr()),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"".as_ptr()),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"a\x01".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"a\x01".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>),
                6,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_5: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_5 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_6 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Vec<libc::c_char> {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Vec<libc::c_char>;
                let __b = __at(__y) as *const Vec<libc::c_char>;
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
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (v).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let s: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put((((*s).len() - 1) as u64));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        temporary!(__tmp_12: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                let mut __tmp_10 = {
                    (((*((Indirection::indirection(
                        (temporary!(__tmp_11, {
                            let __it = (temporary!(__tmp_12 = (v).begin()))
                                .bind_parameter_object()
                                .as_ptr();
                            let __last = (temporary!(__tmp_13 = (v).end()))
                                .bind_parameter_object()
                                .as_ptr();
                            Constructor::construct(
                                (&raw mut __tmp_11),
                                (__it.bind_lvalue_const(),),
                            );
                            if NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            (&raw mut __tmp_11).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            (&raw mut __tmp_11).bind_lvalue(),
                                            __it.bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                            }
                        }))
                        .bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut Vec<libc::c_char>))
                        .len()
                        - 1) as u64)
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_10));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_9,) => {
                    (*__tmp_9).put(
                        (libcc2rs::is_lt(
                            (StrongOrdering::from(
                                (*(v).element((1_usize)))
                                    .compare_chars((*(v).element((2_usize))).chars()),
                            )),
                        )),
                    );
                    &raw mut (*__tmp_9)
                }
            } as *mut Stream),)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put(
                        (((*{
                            let __a: *const _ = (&mut *(v).element((0_usize)));
                            let __b: *const _ = (&mut *(v).element((5_usize)));
                            if LessThanComparable::is_less(
                                __b.bind_lvalue_const(),
                                __a.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .len()
                            - 1) as u64),
                    );
                    &raw mut (*__tmp_8)
                }
            } as *mut Stream),)
            {
                (__tmp_7,) => {
                    (*__tmp_7).put(
                        (((*{
                            let __a: *const _ = (&mut *(v).element((3_usize)));
                            let __b: *const _ = (&mut *(v).element((5_usize)));
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .len()
                            - 1) as u64),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(s, (std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |s| { temporary!(__tmp_14: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_15: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_8(s, ParameterObject::bind(temporary!(__tmp_14 = (v ).begin() )) , ParameterObject::bind(temporary!(__tmp_15 = (v ).end() )) )  });
    {
        temporary!(__tmp_17: std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_16 = {
                    ( ( ((( * std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_17 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::rbegin_24 ( LvalueRef::bind(&raw mut s . __base ) , ) ) ) ) ) , ) ) ).len() - 1) ) as u64 )
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_16));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut a: (Vec<libc::c_char>, i32) = (
        (std::slice::from_raw_parts(
            (c"\xff".as_ptr()),
            (0..)
                .take_while(|&i| *(c"\xff".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec()),
        (1),
    );
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut b: (Vec<libc::c_char>, i32) = (
        (std::slice::from_raw_parts(
            (c"a".as_ptr()),
            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec()),
        (2),
    );
    let _dtor_b = DestroyGuard::new(&raw mut b);
    {
        match (({
            let mut __tmp_19 = {
                (LessThanComparable::is_less(
                    (&mut a).bind_lvalue_const(),
                    (&mut b).bind_lvalue_const(),
                ))
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_19));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_18,) => {
                (*__tmp_18).put(
                    (LessThanComparable::is_less(
                        (&mut b).bind_lvalue_const(),
                        (&mut a).bind_lvalue_const(),
                    )),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut e: Vec<libc::c_char> = std::slice::from_raw_parts(
        ((&[
            (97 as libc::c_char),
            (0 as libc::c_char),
            (98 as libc::c_char),
            (0 as libc::c_char),
        ])
            .as_ptr()),
        (3_usize),
    )
    .to_vec()
    .iter()
    .copied()
    .chain(std::iter::once(0))
    .collect::<Vec<_>>();
    let _dtor_e = DestroyGuard::new(&raw mut e);
    let mut f: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"a".as_ptr()),
        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_f = DestroyGuard::new(&raw mut f);
    {
        temporary!(__tmp_25: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_24: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_26: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                let mut __tmp_23 =
                    { (libcc2rs::is_lt((StrongOrdering::from((e).compare_chars((f).chars()))))) };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_23));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_22,) => {
                    (*__tmp_22).put(
                        (libcc2rs::is_lt((StrongOrdering::from((f).compare_chars((e).chars()))))),
                    );
                    &raw mut (*__tmp_22)
                }
            } as *mut Stream),)
            {
                (__tmp_21,) => {
                    (*__tmp_21).put(
                        (((*{
                            let __a: *const _ = (&mut e);
                            let __b: *const _ = (&mut f);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .len()
                            - 1) as u64),
                    );
                    &raw mut (*__tmp_21)
                }
            } as *mut Stream),)
            {
                (__tmp_20,) => {
                    (*__tmp_20).put(
                        (is_lt(CxxVector::compare_three_way(
                            (temporary!(
                                __tmp_24,
                                Constructor::construct(
                                    (&raw mut __tmp_24),
                                    ((&mut (CxxInitializerList::new(
                                        (temporary!(__tmp_25 = [(e).clone(),])
                                            as *const Vec<libc::c_char>),
                                        1
                                    )))
                                        .bind_parameter_object(),)
                                )
                            ))
                            .bind_lvalue_const(),
                            (temporary!(
                                __tmp_26,
                                Constructor::construct(
                                    (&raw mut __tmp_26),
                                    ((&mut (CxxInitializerList::new(
                                        (temporary!(__tmp_27 = [(f).clone(),])
                                            as *const Vec<libc::c_char>),
                                        1
                                    )))
                                        .bind_parameter_object(),)
                                )
                            ))
                            .bind_lvalue_const(),
                        ))),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<Vec<libc::c_char> >>; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {}
