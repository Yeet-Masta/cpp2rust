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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (std_optional_int_, Vec<libc::c_char>) ; type Pointer = *mut (std_optional_int_, Vec<libc::c_char>) ; type Reference = LvalueRef<(std_optional_int_, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (std_optional_int_, Vec<libc::c_char>) ; type Pointer = *const (std_optional_int_, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(std_optional_int_, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_optional_int__ {
    __empty: u8,
}
impl std_less_std_optional_int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_optional_int_>>,
        b: LvalueRef<Const<std_optional_int_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_optional_int__);
        let a = (a.as_ptr() as *const std_optional_int_);
        let b = (b.as_ptr() as *const std_optional_int_);
        return ({
            let _a: *const std_optional_int_ = a;
            operator_lt_0(LvalueRef::bind(_a), LvalueRef::bind(b))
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
    args: LvalueRef<Const<(std_optional_int_, Vec<libc::c_char>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *const (std_optional_int_, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
    args: RvalueRef<(std_optional_int_, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *mut (std_optional_int_, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
) {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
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
    __return: *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
) {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>,
) {
    let allocator =
        (allocator.as_ptr() as *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>>>,
) {
    let allocator =
        (allocator.as_ptr() as *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(std_optional_int_, Vec<libc::c_char>)>>,
    ) -> LvalueRef<Const<std_optional_int_>> {
        let value = (value.as_ptr() as *const (std_optional_int_, Vec<libc::c_char>));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____
{
    pub __node_:
        *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
    pub __allocator_: *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char_____std_pair_const_std_optional_int___std_basic_string_char____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(std_optional_int_, Vec<libc::c_char>)>>,
    ) {
        let args = (args.as_ptr() as *const (std_optional_int_, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: RvalueRef<(std_optional_int_, Vec<libc::c_char>)>,
    ) {
        let args = (args.as_ptr() as *mut (std_optional_int_, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (std_optional_int_, Vec<libc::c_char>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___
    {
        (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ )
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ );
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl
    std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_
{
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(std_optional_int_, Vec<libc::c_char>)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ );
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ ) ) . value ) ;
    }    pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ );
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_{
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (std_optional_int_, Vec<libc::c_char>) ; type Pointer = *mut (std_optional_int_, Vec<libc::c_char>) ; type Reference = LvalueRef<(std_optional_int_, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (std_optional_int_, Vec<libc::c_char>) ; type Pointer = *const (std_optional_int_, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(std_optional_int_, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_optional_int__,
    allocator_: CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(std_optional_int_, Vec<libc::c_char>)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(std_optional_int_, Vec<libc::c_char>)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_optional_int__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (std_optional_int_, Vec<libc::c_char>)  = (( * values ) ).begin() ; let _last: *const (std_optional_int_, Vec<libc::c_char>)  = (( * values ) ).end() ; std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::insert_42_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_optional_int_ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const std_optional_int_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__lower_bound_79_class_std_optional_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); if ( { let _a: *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___  = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_75_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_optional_int_, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_optional_int_ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const std_optional_int_ ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const std_optional_int_ ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_optional_int_ ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_optional_int_ ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_optional_int_ ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_optional_int_ ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_optional_int_ ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_optional_int_ ) ) , ) ;
;
;
std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : *const (std_optional_int_, Vec<libc::c_char>) , mut last : *const (std_optional_int_, Vec<libc::c_char>) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___  = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_optional_int_, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let args = (args.as_ptr() as *const (std_optional_int_, Vec<libc::c_char>) ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_optional_int___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_optional_int_, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_optional_int___std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let args = (args.as_ptr() as *mut (std_optional_int_, Vec<libc::c_char>) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_optional_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_optional_int_ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const std_optional_int_ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_optional_int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_optional_int_ ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_optional_int_, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_optional_int___std_basic_string_char___value_compare {
    compare_: std_less_std_optional_int__,
}
impl std_map_std_optional_int___std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { pub __base : std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ , }
impl Upcast<std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_> for std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { unsafe fn upcast(__p: *mut std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ) -> *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ) } }
impl Downcast<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____> for std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_ ) -> *mut std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____  { (derived_ptr!(__p, std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____, __base) as *mut std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ) } }
impl std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(std_optional_int_, Vec<libc::c_char>)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(std_optional_int_, Vec<libc::c_char>)> ); std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: u8,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).__empty).write(0);
    }
}
pub static mut nullopt_16: libcc2rs::LazyStatic<std_nullopt_t> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: std_nullopt_t = ZeroInitialization::zero_init();
            std_nullopt_t::constructor_1(&raw mut __v, 0);
            __v
        }
    });
impl std_optional_Id_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<Id>) {
        let value = (value.as_ptr() as *mut Id);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut Id));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_Id_ {
    value_: *mut Id,
}
impl std_optional_Id_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Id>> {
        let this = (this.as_ptr() as *const std_optional_Id_);
        return LvalueRef::bind(&(*(*this).value_));
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_Id_);
        return !(((*this).value_).is_null());
    }
}
impl Destructible for std_optional_Id_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_Id_);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std_optional_Id_ {
    fn default() -> Self {
        unsafe {
            std_optional_Id_ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_optional_int_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value))) as *mut i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_int_ {
    value_: *mut i32,
}
impl std_optional_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        (&raw mut (*this).value_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std_optional_int_>>) {
        let other = (other.as_ptr() as *const std_optional_int_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = (Box::leak(Box::new((*(*other).value_))) as *mut i32);
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std_optional_int_>) {
        let other = (other.as_ptr() as *mut std_optional_int_);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = (Box::leak(Box::new((*(*other).value_))) as *mut i32);
        }
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_optional_int_);
        return LvalueRef::bind(&(*(*this).value_));
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_int_);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn value_or_35_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr() as *const std_optional_int_);
        let other = (other.as_ptr() as *mut i32);
        if !(((*this).value_).is_null()) {
            return (*(*this).value_);
        }
        return ((*other) as i32);
    }
}
impl Destructible for std_optional_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_int_);
        {
            let __p = (*this).value_;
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
#[derive(CppRecord)]
pub struct std_optional_std_basic_string_char__ {
    value_: *mut Vec<libc::c_char>,
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_deref_25(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const std_optional_std_basic_string_char__);
        return LvalueRef::bind(&(*(*this).value_));
    }
    pub unsafe fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_std_basic_string_char__);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn operator_assign_18_const_char_ptr_0(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_const_char_ptr_>,
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        let other = (other.as_ptr() as *mut std_optional_const_char_ptr_);
        if !(std_optional_const_char_ptr_::has_value(LvalueRef::bind(&raw const (*other)))) {
            std_optional_std_basic_string_char__::reset(LvalueRef::bind(this));
        } else if !(((*this).value_).is_null()) {
            {
                let mut __tmp_4 = {
                    (*((std_optional_const_char_ptr_::operator_deref_27(RvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut *const libc::c_char))
                };
                let mut __s =
                    ::std::slice::from_raw_parts((__tmp_4), libc::strlen((__tmp_4))).to_vec();
                __s.push(0);
                (*(*this).value_) = __s;
            };
        } else {
            (*this).value_ = (Box::leak(Box::new({
                let mut __tmp_5 = {
                    (*((std_optional_const_char_ptr_::operator_deref_27(RvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut *const libc::c_char))
                };
                std::slice::from_raw_parts(
                    (__tmp_5),
                    (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) as *mut Vec<libc::c_char>);
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_optional_std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std_optional_std_basic_string_char__ {
    fn default() -> Self {
        unsafe {
            std_optional_std_basic_string_char__ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_optional_const_char_ptr_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 5]) {
        (&raw mut (*this).value_)
            .write((Box::leak(Box::new((*value).as_ptr())) as *mut *const libc::c_char));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_const_char_ptr_ {
    value_: *mut *const libc::c_char,
}
impl std_optional_const_char_ptr_ {
    pub unsafe fn operator_deref_27(this: RvalueRef<Self>) -> RvalueRef<*const libc::c_char> {
        let this = (this.as_ptr() as *mut std_optional_const_char_ptr_);
        return RvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_optional_const_char_ptr_);
        return !(((*this).value_).is_null());
    }
}
impl Destructible for std_optional_const_char_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_const_char_ptr_);
        {
            let __p = (*this).value_;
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
pub struct std_cpp2rust_optional_unusable {
    __empty: u8,
}
impl std_cpp2rust_optional_unusable {}
impl std_optional_Id_ {}
impl std_optional_int_ {}
impl std_optional_const_char_ptr_ {}
pub unsafe fn operator_eq_17(
    a: LvalueRef<Const<std_optional_Id_>>,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_Id_);
    let b = (b.as_ptr() as *const std_optional_Id_);
    return ((std_optional_Id_::has_value(LvalueRef::bind(&raw const (*a))) as i32)
        == (std_optional_Id_::has_value(LvalueRef::bind(&raw const (*b))) as i32))
        && ((!(std_optional_Id_::has_value(LvalueRef::bind(&raw const (*a)))))
            || ({
                let __object = &raw const (*((std_optional_Id_::operator_deref_25(LvalueRef::bind(
                    &raw const (*a),
                )))
                .as_ptr() as *const Id));
                let _o: *const Id =
                    &(*((std_optional_Id_::operator_deref_25(LvalueRef::bind(&raw const (*b))))
                        .as_ptr() as *const Id));
                Id::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_o))
            }));
}
pub unsafe fn operator_lt_18(
    a: LvalueRef<Const<std_optional_Id_>>,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_Id_);
    let b = (b.as_ptr() as *const std_optional_Id_);
    return (std_optional_Id_::has_value(LvalueRef::bind(&raw const (*b))))
        && ((!(std_optional_Id_::has_value(LvalueRef::bind(&raw const (*a)))))
            || ({
                let __object = &raw const (*((std_optional_Id_::operator_deref_25(LvalueRef::bind(
                    &raw const (*a),
                )))
                .as_ptr() as *const Id));
                let _o: *const Id =
                    &(*((std_optional_Id_::operator_deref_25(LvalueRef::bind(&raw const (*b))))
                        .as_ptr() as *const Id));
                Id::operator_lt(LvalueRef::bind(__object), LvalueRef::bind(_o))
            }));
}
pub unsafe fn operator_lt_0(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_int_);
    let b = (b.as_ptr() as *const std_optional_int_);
    return (std_optional_int_::has_value(LvalueRef::bind(&raw const (*b))))
        && ((!(std_optional_int_::has_value(LvalueRef::bind(&raw const (*a)))))
            || ((*((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const i32))
                < (*((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw const (*b))))
                    .as_ptr() as *const i32))));
}
pub unsafe fn operator_eq_19(
    mut _a0: std_nullopt_t,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let b = (b.as_ptr() as *const std_optional_Id_);
    return !(std_optional_Id_::has_value(LvalueRef::bind(&raw const (*b))));
}
pub unsafe fn operator_ne_20(
    mut _a0: std_nullopt_t,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let b = (b.as_ptr() as *const std_optional_Id_);
    return std_optional_Id_::has_value(LvalueRef::bind(&raw const (*b)));
}
pub unsafe fn operator_lt_21(
    mut _a0: std_nullopt_t,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let b = (b.as_ptr() as *const std_optional_Id_);
    return std_optional_Id_::has_value(LvalueRef::bind(&raw const (*b)));
}
pub unsafe fn operator_gt_22(
    a: LvalueRef<Const<std_optional_Id_>>,
    mut _a1: std_nullopt_t,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_Id_);
    return std_optional_Id_::has_value(LvalueRef::bind(&raw const (*a)));
}
pub unsafe fn operator_eq_23(
    a: LvalueRef<Const<std_optional_Id_>>,
    b: LvalueRef<Const<Id>>,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_Id_);
    let b = (b.as_ptr() as *const Id);
    return (std_optional_Id_::has_value(LvalueRef::bind(&raw const (*a))))
        && (Id::operator_eq(
            LvalueRef::bind(
                &raw const (*((std_optional_Id_::operator_deref_25(LvalueRef::bind(
                    &raw const (*a),
                )))
                .as_ptr() as *const Id)),
            ),
            LvalueRef::bind(b),
        ));
}
pub unsafe fn operator_eq_24(
    a: LvalueRef<Const<Id>>,
    b: LvalueRef<Const<std_optional_Id_>>,
) -> bool {
    let a = (a.as_ptr() as *const Id);
    let b = (b.as_ptr() as *const std_optional_Id_);
    return (std_optional_Id_::has_value(LvalueRef::bind(&raw const (*b))))
        && (Id::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(
                &(*((std_optional_Id_::operator_deref_25(LvalueRef::bind(&raw const (*b)))).as_ptr()
                    as *const Id)),
            ),
        ));
}
pub unsafe fn operator_ne_25(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: *const [libc::c_char; 2],
) -> bool {
    let a = (a.as_ptr() as *const std_optional_std_basic_string_char__);
    return (!(std_optional_std_basic_string_char__::has_value(LvalueRef::bind(&raw const (*a)))))
        || (match (
            (((std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind(
                &raw const (*a),
            )))
            .as_ptr() as *const Vec<libc::c_char>) as *const Vec<libc::c_char>),
            { (*b).as_ptr() },
        ) {
            (__tmp_6, mut __tmp_7) => {
                (*__tmp_6) != {
                    std::slice::from_raw_parts(
                        (__tmp_7),
                        (0..).take_while(|&i| *(__tmp_7).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }
            }
        });
}
pub unsafe fn operator_gt_26(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: *const [libc::c_char; 2],
) -> bool {
    let a = (a.as_ptr() as *const std_optional_std_basic_string_char__);
    return (std_optional_std_basic_string_char__::has_value(LvalueRef::bind(&raw const (*a))))
        && (basic_string_operator_Greater_27(
            LvalueRef::bind(
                &(*((std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind(
                    &raw const (*a),
                )))
                .as_ptr() as *const Vec<libc::c_char>)),
            ),
            (*b).as_ptr(),
        ));
}
pub unsafe fn operator_le_28(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let a = (a.as_ptr() as *const std_optional_std_basic_string_char__);
    let b = (b.as_ptr() as *const Vec<libc::c_char>);
    return (!(std_optional_std_basic_string_char__::has_value(LvalueRef::bind(&raw const (*a)))))
        || ((*((std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const Vec<libc::c_char>))
            .compare_chars((*b).chars())
            .is_le());
}
pub unsafe fn operator_ge_29(
    a: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    b: *const [libc::c_char; 2],
) -> bool {
    let a = (a.as_ptr() as *const std_optional_std_basic_string_char__);
    return (std_optional_std_basic_string_char__::has_value(LvalueRef::bind(&raw const (*a))))
        && (basic_string_operator_GreaterEqual_30(
            LvalueRef::bind(
                &(*((std_optional_std_basic_string_char__::operator_deref_25(LvalueRef::bind(
                    &raw const (*a),
                )))
                .as_ptr() as *const Vec<libc::c_char>)),
            ),
            (*b).as_ptr(),
        ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Id {
    pub v: i32,
}
impl Id {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Id>>) -> bool {
        let this = (this.as_ptr() as *const Id);
        let o = (o.as_ptr() as *const Id);
        return (((*this).v) == ((*o).v));
    }
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Id>>) -> bool {
        let this = (this.as_ptr() as *const Id);
        let o = (o.as_ptr() as *const Id);
        return (((*this).v) < ((*o).v));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, (std_optional_Id_), |a| {
        temporary!(__tmp_8: Id = ZeroInitialization::zero_init());
        std_optional_Id_::constructor_6_1(a, RvalueRef::bind(temporary!(__tmp_8 = Id { v: 1 })))
    });
    let mut b: std_optional_Id_ = <std_optional_Id_>::default();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    {
        temporary!(__tmp_17: Id = ZeroInitialization::zero_init());
        temporary!(__tmp_18: Id = ZeroInitialization::zero_init());
        {
            match ((match ((match ((match (({
                match ((match ((match (({
                    let mut __tmp_16 = {
                        ({
                            let _a: *const std_optional_Id_ = &a;
                            temporary!(__tmp_17 = Id { v: 1 });
                            operator_eq_23(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_17))
                        })
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((__tmp_16));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_15,) => {
                        (*__tmp_15).put(
                            ({
                                temporary!(__tmp_18 = Id { v: 2 });
                                operator_eq_24(LvalueRef::bind(&mut __tmp_18), LvalueRef::bind(&a))
                            }),
                        );
                        &raw mut (*__tmp_15)
                    }
                } as *mut Stream),)
                {
                    (__tmp_14,) => {
                        (*__tmp_14).put(
                            ({
                                let _a: *const std_optional_Id_ = &b;
                                operator_lt_18(LvalueRef::bind(_a), LvalueRef::bind(&a))
                            }),
                        );
                        &raw mut (*__tmp_14)
                    }
                } as *mut Stream),)
                {
                    (__tmp_13,) => {
                        (*__tmp_13).put(
                            ({
                                let _a: *const std_optional_Id_ = &a;
                                operator_eq_17(LvalueRef::bind(_a), LvalueRef::bind(&b))
                            }),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((true));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_12,) => {
                    (*__tmp_12).put(
                        ({
                            let _arg0: std_nullopt_t =
                                (*libcc2rs::LazyStatic::get(&raw mut nullopt_16));
                            operator_eq_19(_arg0, LvalueRef::bind(&b))
                        }),
                    );
                    &raw mut (*__tmp_12)
                }
            } as *mut Stream),)
            {
                (__tmp_11,) => {
                    (*__tmp_11).put(
                        ({
                            let _arg0: std_nullopt_t =
                                (*libcc2rs::LazyStatic::get(&raw mut nullopt_16));
                            operator_ne_20(_arg0, LvalueRef::bind(&a))
                        }),
                    );
                    &raw mut (*__tmp_11)
                }
            } as *mut Stream),)
            {
                (__tmp_10,) => {
                    (*__tmp_10).put(
                        ({
                            let _arg0: std_nullopt_t =
                                (*libcc2rs::LazyStatic::get(&raw mut nullopt_16));
                            operator_lt_21(_arg0, LvalueRef::bind(&a))
                        }),
                    );
                    &raw mut (*__tmp_10)
                }
            } as *mut Stream),)
            {
                (__tmp_9,) => {
                    (*__tmp_9).put(
                        ({
                            let _a: *const std_optional_Id_ = &a;
                            operator_gt_22(
                                LvalueRef::bind(_a),
                                (*libcc2rs::LazyStatic::get(&raw mut nullopt_16)),
                            )
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(m, (std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____ ), |m| { temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());temporary!(__tmp_20: [ (std_optional_int_, Vec<libc::c_char>) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_19: CxxInitializerList<(std_optional_int_, Vec<libc::c_char>)> = ZeroInitialization::zero_init());std_map_std_optional_int___std_basic_string_char___std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char____::constructor_11(m, ParameterObject::bind(temporary!(__tmp_19 = CxxInitializerList::new(((temporary!(__tmp_20, { ( { temporary!(__tmp_21 = 1 ); pair_construct_31 ( &raw mut (*&raw mut __tmp_20)[0] , RvalueRef ::bind ( & mut __tmp_21 ) , & std::mem::transmute(*b"one\0") , ) } ) ;
pair_construct_32 ( &raw mut (*&raw mut __tmp_20)[1] , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut nullopt_16)) ) , & std::mem::transmute(*b"none\0") , ) ;
} )  as *const (std_optional_int_, Vec<libc::c_char>) )), 2) )) )  });
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ = std___cpp2rust_tree_std_optional_int___std_pair_const_std_optional_int___std_basic_string_char____std___cpp2rust_key_of_map_std_optional_int___std_basic_string_char____std_less_std_optional_int____std_allocator_std_pair_const_std_optional_int___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_  = & __begin1 ;
            operator_ne_15(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_33 : *mut (std_optional_int_, Vec<libc::c_char>) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (std_optional_int_, Vec<libc::c_char>) ) ) ;
                let k: *const std_optional_int_ = &mut *(*__decomp_33).get_mut::<0>();
                let v: *mut Vec<libc::c_char> = &mut *(*__decomp_33).get_mut::<1>();
                {
                    temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
                    {
                        {
                            let mut __tmp_22 = {
                                ({
                                    temporary!(__tmp_23 = -1_i32);
                                    std_optional_int_::value_or_35_int(
                                        LvalueRef::bind(&raw const (*k)),
                                        RvalueRef::bind(&mut __tmp_23),
                                    )
                                })
                            };
                            (*libcc2rs::cout_unsafe()).put((__tmp_22));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*v))));
                        }
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    let mut s: std_optional_std_basic_string_char__ =
        <std_optional_std_basic_string_char__>::default();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_26 = {
                    ({
                        let _a: *const std_optional_std_basic_string_char__ = &s;
                        operator_ge_29(LvalueRef::bind(_a), &std::mem::transmute(*b"a\0"))
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_26));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_25,) => {
                    (*__tmp_25).put(
                        ({
                            let _a: *const std_optional_std_basic_string_char__ = &s;
                            operator_ne_25(LvalueRef::bind(_a), &std::mem::transmute(*b"a\0"))
                        }),
                    );
                    &raw mut (*__tmp_25)
                }
            } as *mut Stream),)
            {
                (__tmp_24,) => {
                    (*__tmp_24).put(
                        ({
                            let _a: *const std_optional_std_basic_string_char__ = &s;
                            temporary!(
                                __tmp_27 = std::slice::from_raw_parts(
                                    (c"b".as_ptr()),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            );
                            operator_le_28(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_27))
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_28: std_optional_const_char_ptr_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_28,
                std_optional_const_char_ptr_::constructor_6_1(
                    &raw mut __tmp_28,
                    &std::mem::transmute(*b"conv\0")
                )
            );
            std_optional_std_basic_string_char__::operator_assign_18_const_char_ptr_0(
                LvalueRef::bind(&raw mut s),
                RvalueRef::bind(&mut __tmp_28),
            )
        })
    };
    {
        match (({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                (&(*((std_optional_std_basic_string_char__::operator_deref_26(LvalueRef::bind(
                    &raw mut s,
                )))
                .as_ptr() as *mut Vec<libc::c_char>))),
            ));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_29,) => {
                (*__tmp_29).put(
                    ({
                        let _a: *const std_optional_std_basic_string_char__ = &s;
                        operator_gt_26(LvalueRef::bind(_a), &std::mem::transmute(*b"a\0"))
                    }),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn pair_construct_31(
    __return: *mut (std_optional_int_, Vec<libc::c_char>),
    first: RvalueRef<i32>,
    second: *const [libc::c_char; 4],
) {
    let first = (first.as_ptr() as *mut i32);
    {
        std_optional_int_::constructor_6_1(&raw mut (*__return).0, RvalueRef::bind(first));
        (&raw mut (*__return).1).write({
            let mut __tmp_30 = { (*second).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_30),
                (0..).take_while(|&i| *(__tmp_30).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    };
    return;
}
pub unsafe fn pair_construct_32(
    __return: *mut (std_optional_int_, Vec<libc::c_char>),
    first: LvalueRef<Const<std_nullopt_t>>,
    second: *const [libc::c_char; 5],
) {
    let first = (first.as_ptr() as *const std_nullopt_t);
    {
        std_optional_int_::constructor_2(&raw mut (*__return).0, (*first));
        (&raw mut (*__return).1).write({
            let mut __tmp_31 = { (*second).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_31),
                (0..).take_while(|&i| *(__tmp_31).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    };
    return;
}
pub unsafe fn basic_string_operator_Greater_27(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    mut b: *const libc::c_char,
) -> bool {
    let a = (a.as_ptr() as *const Vec<libc::c_char>);
    return (((*a).compare_chars(&::std::slice::from_raw_parts((b), libc::strlen((b))).to_vec())
        as i32)
        > (0));
}
pub unsafe fn basic_string_operator_GreaterEqual_30(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    mut b: *const libc::c_char,
) -> bool {
    let a = (a.as_ptr() as *const Vec<libc::c_char>);
    return (((*a).compare_chars(&::std::slice::from_raw_parts((b), libc::strlen((b))).to_vec())
        as i32)
        >= (0));
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(std_optional_int_, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_optional_int_, Vec<libc::c_char>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_optional_int_, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_optional_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_optional_int_::constructor_4(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_optional_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_optional_int_::constructor_4(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_optional_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_optional_int_::constructor_5(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_optional_int___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl CopyAssignable for std_optional_Id_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_Id_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_Id_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_Id_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_const_char_ptr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_const_char_ptr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_const_char_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_std_basic_string_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut nullopt_16);
}
