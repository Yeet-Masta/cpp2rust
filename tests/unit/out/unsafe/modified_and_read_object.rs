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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *mut (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *const (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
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
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args: RvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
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
    __return: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args: RvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>)>,
    ) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = key.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace(&mut (*key), vec![0]));
            (&raw mut (*&raw mut (*this).value).1).write(vec![0]);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, Vec<libc::c_char>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_tree_next_10(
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
pub unsafe fn __cpp2rust_tree_previous_11(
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
pub unsafe fn __cpp2rust_tree_replace_12(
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
pub unsafe fn __cpp2rust_tree_rotate_left_13(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_12(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_14(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_12(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_15(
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
                __cpp2rust_tree_rotate_left_13(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_14(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_14(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_13(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, Vec<libc::c_char>) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value as *mut (Vec<libc::c_char>, Vec<libc::c_char>)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *mut (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *const (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>)  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___std_basic_string_char___value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ , }
impl std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_3, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  =   { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct F {
    pub a: Vec<libc::c_char>,
    pub b: Vec<libc::c_char>,
    pub v: CxxVector<i32>,
    pub w: CxxVector<i32>,
    pub t: [Vec<libc::c_char>; 2],
}
impl F {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<F>) {
        let _a0 = _a0.as_ptr() as *mut F;
        (&raw mut (*this).a).write(std::mem::replace(&mut (*_a0).a, vec![0]));
        (&raw mut (*this).b).write(std::mem::replace(&mut (*_a0).b, vec![0]));
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        Constructor::construct(&raw mut (*this).w, ((&mut (*_a0).w).bind_rvalue(),));
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            std::mem::replace(&mut (*_a0).t[__i], vec![0])
        }));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(
            std::slice::from_raw_parts(
                c"x".as_ptr(),
                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        (&raw mut (*this).b).write(
            std::slice::from_raw_parts(
                c"y".as_ptr(),
                (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        Constructor::construct(
            &raw mut (*this).v,
            (
                (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                    .bind_parameter_object(),
            ),
        );
        Constructor::construct(
            &raw mut (*this).w,
            (
                (&mut (CxxInitializerList::new(&mut ([3]) as *const i32, 1)))
                    .bind_parameter_object(),
            ),
        );
        (&raw mut (*this).t).write(std::array::from_fn::<_, 2, _>(|_| vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W {
    pub f: F,
    pub out: Vec<libc::c_char>,
}
impl W {
    pub unsafe fn go(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut W;
        {
            ((*this).out).append_chars(((*this).f.a).chars());
        };
        {
            ((*this).f.a).append_chars(((*this).f.b).chars());
        };
        {
            ((*this).f.b).append_chars(((*this).f.a).chars());
        };
        CopyAssignable::copy_assign(
            (&mut (*this).f.v).bind_lvalue(),
            (&mut (*this).f.w).bind_lvalue_const(),
        )
        .as_ptr();
        {
            (*this).f.a = ((*this).f.b).clone();
        };
        {
            temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut (*this).f.v).bind_lvalue(),
                (temporary!(
                    __tmp_5,
                    Constructor::construct(
                        &raw mut __tmp_5,
                        ((&mut (((*this).f.v).end())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (((*this).f.w).begin())).bind_parameter_object(),
                (&mut (((*this).f.w).end())).bind_parameter_object(),
            )
        };
        {
            ((*this).f.a).insert_chars(0_usize, ((*this).f.b).chars());
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_ptr() as *mut W;
        F::constructor_3(&raw mut (*this).f, RvalueRef::bind(&mut (*_a0).f));
        (&raw mut (*this).out).write(std::mem::replace(&mut (*_a0).out, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        F::constructor_1(&raw mut (*this).f);
        (&raw mut (*this).out).write(vec![0]);
    }
}
pub unsafe fn test_0_17() -> i32 {
    object!(w, W::constructor_1());
    W::go(LvalueRef::bind(&raw mut w));
    {
        match ({
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w.out));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w.f.a));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w.f.b));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_6,) => {
                (*__tmp_6).put(((w.f.v).size()) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    return 0;
}
pub unsafe fn app_18(x: LvalueRef<Vec<libc::c_char>>, y: LvalueRef<Const<Vec<libc::c_char>>>) {
    let x = x.as_ptr() as *mut Vec<libc::c_char>;
    let y = y.as_ptr() as *const Vec<libc::c_char>;
    {
        (*x).append_chars((*y).chars());
    };
}
pub unsafe fn test_1_19() -> i32 {
    object!(f, F::constructor_1());
    let mut p: *mut F = &mut f as *mut F;
    {
        ((*p).a).append_chars(((*p).b).chars());
    };
    {
        let _x: *mut Vec<libc::c_char> = &mut f.a;
        let _y: *const Vec<libc::c_char> = &f.b;
        app_18(LvalueRef::bind(_x), LvalueRef::bind(_y))
    };
    {
        let _x: *mut Vec<libc::c_char> = &mut f.a;
        let _y: *const Vec<libc::c_char> = &f.a;
        app_18(LvalueRef::bind(_x), LvalueRef::bind(_y))
    };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"q".as_ptr(),
        (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        let _x: *mut Vec<libc::c_char> = &mut s;
        let _y: *const Vec<libc::c_char> = &s;
        app_18(LvalueRef::bind(_x), LvalueRef::bind(_y))
    };
    {
        let mut __tmp_7 = { (s).clone() };
        (s).append_chars((__tmp_7).chars());
    };
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&f.a));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&s));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    return 0;
}
pub unsafe fn test_2_20() -> i32 {
    object!(v, CxxVector<Vec<libc::c_char>>, |v| {
        temporary!(__tmp_8: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_8 = [
                        std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"b".as_ptr(),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    match (
        { (*(v).element(1_usize)).clone() },
        &mut *(v).element(0_usize) as *mut Vec<libc::c_char>,
    ) {
        (mut __tmp_9, __tmp_10) => {
            (*__tmp_10).append_chars((__tmp_9).chars());
        }
    };
    match (&mut *(v).element(1_usize) as *mut Vec<libc::c_char>, {
        (*(v).element(1_usize)).clone()
    }) {
        (__tmp_11, mut __tmp_12) => {
            (*__tmp_11).append_chars((__tmp_12).chars());
        }
    };
    CxxVector::push_back(
        (&mut v).bind_lvalue(),
        (&mut *(v).element(0_usize)).bind_lvalue_const(),
    );
    object!(f, F::constructor_1());
    {
        (f.t[(0) as usize]).append_chars((f.a).chars());
    };
    {
        temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            f.t[(1) as usize] = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_13 = {
                        let mut __s = (f.t[(0) as usize]).clone();
                        __s.append_chars((f.b).chars());
                        __s
                    }
                ))),
                vec![0],
            );
        }
    };
    {
        let mut __tmp_14 = { (f.t[(0) as usize]).clone() };
        (f.t[(1) as usize]).append_chars((__tmp_14).chars());
    };
    object!(g, F::constructor_1());
    {
        (g.a).append_chars((f.a).chars());
    };
    let r: *mut CxxVector<Vec<libc::c_char>> = &mut v;
    match (
        { (*(*r).element(1_usize)).clone() },
        &mut *(*r).element(0_usize) as *mut Vec<libc::c_char>,
    ) {
        (mut __tmp_15, __tmp_16) => {
            (*__tmp_16).append_chars((__tmp_15).chars());
        }
    };
    {
        {
            {
                match (match ({
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*(v).element(0_usize))));
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream,)
                {
                    (__tmp_18,) => {
                        (*__tmp_18).put_str(&string_bytes(&(*(v).element(1_usize))));
                        &raw mut (*__tmp_18)
                    }
                } as *mut Stream,)
                {
                    (__tmp_17,) => {
                        (*__tmp_17).put_str(&string_bytes(&(*(v).element(2_usize))));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&f.t[(1) as usize]));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&g.a));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
        }
    };
    return 0;
}
pub unsafe fn test_3_21() -> i32 {
    object!(f, F::constructor_1());
    let mut p: *mut F = &mut f as *mut F;
    {
        let _self_: *mut Vec<libc::c_char> = &mut (*p).a;
        let _other: *mut Vec<libc::c_char> = &mut (*p).b;
        basic_string_swap_22(LvalueRef::bind(_self_), LvalueRef::bind(_other))
    };
    swap((&mut (*p).v).bind_lvalue(), (&mut (*p).w).bind_lvalue());
    Swappable::swap((&mut (*p).v).bind_lvalue(), (&mut (*p).w).bind_lvalue());
    if (&(*p).a) == (&(*p).b) {
        return 1;
    }
    ({
        let _self_: *mut Vec<libc::c_char> = &mut (*p).a;
        let _other: *const Vec<libc::c_char> = &(*p).b;
        basic_string_assign_23(LvalueRef::bind(_self_), LvalueRef::bind(_other))
    });
    {
        let _self_: *mut Vec<libc::c_char> = &mut (*p).a;
        let _other: *const Vec<libc::c_char> = &(*p).b;
        basic_string_replace_24(
            LvalueRef::bind(_self_),
            0_usize,
            1_usize,
            LvalueRef::bind(_other),
        )
    };
    object!(m, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1());
    {
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ( ((  { temporary!(__tmp_20 = std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_20 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_19,) => { {let __s = ::std::slice::from_raw_parts( c"z" .as_ptr()  , libc::strlen( c"z" .as_ptr()  )).to_vec(); (  * __tmp_19   ).append_chars(&__s);} } }
    };
    let mut q : *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ =   & mut m as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____   ;
    {
        temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ( ((  { temporary!(__tmp_22 = std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut (   * q   ) ) , RvalueRef ::bind ( & mut __tmp_22 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )  as *const Vec<libc::c_char>  ,  ((  { temporary!(__tmp_24 = std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut (   * q   ) ) , RvalueRef ::bind ( & mut __tmp_24 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_21, __tmp_23,) => { {(  * __tmp_23   ).append_chars((  * __tmp_21   ).chars());} } }
    };
    {
        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (match (match (match ({
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*p).a));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*p).b));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_28,) => {
                    (*__tmp_28).put((((*p).v).size()) as u64);
                    &raw mut (*__tmp_28)
                }
            } as *mut Stream,)
            {
                (__tmp_27,) => {
                    (  * __tmp_27   ).put_str(&string_bytes( &( * ((  { temporary!(__tmp_29 = std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_29 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                    &raw mut (*__tmp_27)
                }
            } as *mut Stream,)
            {
                (__tmp_26,) => {
                    (*__tmp_26).put(((*p).a).compare_chars(((*p).b).chars()).is_lt());
                    &raw mut (*__tmp_26)
                }
            } as *mut Stream,)
            {
                (__tmp_25,) => {
                    (*__tmp_25).put((((*p).a).find_chars(((*p).b).chars(), 0_usize)) as u64);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        }
    };
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Node { pub name : Vec<libc::c_char> , pub kids : CxxVector<Node> , pub tags : CxxVector<Vec<libc::c_char>> , pub m : std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ , }
impl Node {
    pub unsafe fn grow(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Node;
        match (
            &mut (*this).name as *const Vec<libc::c_char>,
            &mut (*((*this).kids).element((((*this).kids).size()).wrapping_sub(1_usize))).name
                as *mut Vec<libc::c_char>,
        ) {
            (__tmp_30, __tmp_31) => {
                (*__tmp_31).append_chars((*__tmp_30).chars());
            }
        };
        match (
            &mut *((*this).tags).element(0_usize) as *const Vec<libc::c_char>,
            &mut *((*this).tags).element((((*this).tags).size()).wrapping_sub(1_usize))
                as *mut Vec<libc::c_char>,
        ) {
            (__tmp_32, __tmp_33) => {
                (*__tmp_33) = (*__tmp_32).clone();
            }
        };
        CxxVector::push_back(
            (&mut (*this).tags).bind_lvalue(),
            (&mut *((*this).tags).back()).bind_lvalue_const(),
        );
        match (
            { (*((*this).tags).front()).clone() },
            &mut *((*this).tags).back() as *mut Vec<libc::c_char>,
        ) {
            (mut __tmp_34, __tmp_35) => {
                (*__tmp_35).append_chars((__tmp_34).chars());
            }
        };
        {
            temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
            match ( &mut *(( * this ) . tags ).element( 0_usize  )  as *const Vec<libc::c_char>  ,  ((  { temporary!(__tmp_38 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut ( * this ) . m ) , RvalueRef ::bind ( & mut __tmp_38 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_36, __tmp_37,) => { {( * __tmp_37 ) =  (  * __tmp_36   ).clone()  ;
} } }
        };
        {
            temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());
            match ( & mut ( * this ) . name  as *const Vec<libc::c_char>  ,  ((  { temporary!(__tmp_41 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut ( * this ) . m ) , RvalueRef ::bind ( & mut __tmp_41 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_39, __tmp_40,) => { {(  * __tmp_40   ).append_chars((  * __tmp_39   ).chars());} } }
        };
        {
            temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (( * this ) . name ).append_chars((  * ((  { temporary!(__tmp_42 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut ( * this ) . m ) , RvalueRef ::bind ( & mut __tmp_42 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )   ).chars());
            }
        };
        {
            temporary!(__tmp_43: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).name = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_43 = {
                            let mut __s = ((*this).name).clone();
                            __s.append_chars(((*this).name).chars());
                            __s
                        }
                    ))),
                    vec![0],
                );
            }
        };
        {
            temporary!(__tmp_44: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            CxxVector::insert(
                (&mut (*this).tags).bind_lvalue(),
                (temporary!(
                    __tmp_44,
                    Constructor::construct(
                        &raw mut __tmp_44,
                        ((&mut (((*this).tags).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut *((*this).tags).element(1_usize)).bind_lvalue_const(),
            )
        };
        CxxVector::push_back(
            (&mut (*((*this).kids).element(0_usize)).tags).bind_lvalue(),
            (&mut (*this).name).bind_lvalue_const(),
        );
        {
            let _self_: *mut Vec<libc::c_char> = &mut (*this).name;
            let _other: *const Vec<libc::c_char> = &(*((*this).tags).element(0_usize));
            basic_string_append_25(
                LvalueRef::bind(_self_),
                LvalueRef::bind(_other),
                0_usize,
                1_usize,
            )
        };
        if ((*this).name)
            .compare_chars((*((*this).tags).element(0_usize)).chars())
            .is_lt()
        {
            {
                let mut __s =
                    ::std::slice::from_raw_parts(c"bad".as_ptr(), libc::strlen(c"bad".as_ptr()))
                        .to_vec();
                __s.push(0);
                ((*this).name) = __s;
            };
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.as_ptr() as *const Node;
        (&raw mut (*this).name).write(((*_a0).name).clone());
        Constructor::construct(&raw mut (*this).kids, ((&(*_a0).kids).bind_lvalue_const(),));
        Constructor::construct(&raw mut (*this).tags, ((&(*_a0).tags).bind_lvalue_const(),));
        std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(&raw mut (*this).m, LvalueRef::bind(& ( * _a0 ) . m )) ;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_ptr() as *mut Node;
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        Constructor::construct(&raw mut (*this).kids, ((&mut (*_a0).kids).bind_rvalue(),));
        Constructor::construct(&raw mut (*this).tags, ((&mut (*_a0).tags).bind_rvalue(),));
        std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_4(&raw mut (*this).m, RvalueRef::bind(& mut ( * _a0 ) . m )) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).name).write(vec![0]);
        Constructor::construct(&raw mut (*this).kids, ());
        Constructor::construct(&raw mut (*this).tags, ());
        std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1(&raw mut (*this).m) ;
    }
}
pub unsafe fn test_4_26() -> i32 {
    object!(n, Node::constructor_1());
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"n".as_ptr(), libc::strlen(c"n".as_ptr())).to_vec();
        __s.push(0);
        (n.name) = __s;
    };
    {
        temporary!(__tmp_45: Node = ZeroInitialization::zero_init());
        CxxVector::push_back((& mut n . kids ).bind_lvalue(), (temporary!(__tmp_45, { (&raw mut (*&raw mut __tmp_45).name).write(std::slice::from_raw_parts( c"kid" .as_ptr()  , (0..).take_while(|&i| *(c"kid" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) ;
Constructor::construct( &raw mut (*&raw mut __tmp_45).kids , ()) ;
Constructor::construct( &raw mut (*&raw mut __tmp_45).tags , ()) ;
std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1(&raw mut (*&raw mut __tmp_45).m) ;
} )).bind_rvalue())
    };
    {
        temporary!(__tmp_47: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_46: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            CxxVector::assign_list(
                (&mut n.tags).bind_lvalue(),
                (temporary!(
                    __tmp_46 = CxxInitializerList::new(
                        temporary!(
                            __tmp_47 = [
                                std::slice::from_raw_parts(
                                    c"a".as_ptr(),
                                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"b".as_ptr(),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                            ]
                        ) as *const Vec<libc::c_char>,
                        2
                    )
                ))
                .bind_parameter_object(),
            );
        }
    };
    Node::grow(LvalueRef::bind(&raw mut n));
    match ({
        match ({
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&n.name));
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_49,) => {
                (*__tmp_49).put_str(&string_bytes(&(*(n.kids).element(0_usize)).name));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_48,) => {
            (*__tmp_48).put_str(&string_bytes(
                &(*((*(n.kids).element(0_usize)).tags).element(0_usize)),
            ));
        }
    };
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (n.tags).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (n.tags).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let t: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*t)));
                }
            };
        }
    }
    {
        temporary!(__tmp_51: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ({
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_50,) => {
                    (  * __tmp_50   ).put_str(&string_bytes( &( * ((  { temporary!(__tmp_51 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut n . m ) , RvalueRef ::bind ( & mut __tmp_51 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(vv, CxxVector<CxxVector<i32>>, |vv| {
        temporary!(__tmp_52: [ CxxVector<i32> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            vv,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_52, {
                    Constructor::construct(
                        &raw mut (*&raw mut __tmp_52)[0],
                        (
                            (&mut (CxxInitializerList::new(&mut ([1]) as *const i32, 1)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::construct(
                        &raw mut (*&raw mut __tmp_52)[1],
                        (
                            (&mut (CxxInitializerList::new(&mut ([2, 3]) as *const i32, 2)))
                                .bind_parameter_object(),
                        ),
                    );
                }) as *const CxxVector<i32>,
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    match (&mut *(vv).element(1_usize) as *const CxxVector<i32>,) {
        (__tmp_53,) => CopyAssignable::copy_assign(
            (&mut *(vv).element(0_usize)).bind_lvalue(),
            (__tmp_53).bind_lvalue_const(),
        )
        .as_ptr(),
    };
    CxxVector::push_back(
        (&mut vv).bind_lvalue(),
        (&mut *(vv).element(0_usize)).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_54: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut *(vv).element(1_usize)).bind_lvalue(),
            (temporary!(
                __tmp_54,
                Constructor::construct(
                    &raw mut __tmp_54,
                    ((&mut ((*(vv).element(1_usize)).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut ((*(vv).element(0_usize)).begin())).bind_parameter_object(),
            (&mut ((*(vv).element(0_usize)).end())).bind_parameter_object(),
        )
    };
    (*(*(vv).element(1_usize)).element(((*(vv).element(1_usize)).size()).wrapping_sub(1_usize))) =
        *(*(vv).element(1_usize)).element(0_usize);
    {
        match (match ({
            let mut __tmp_57 = { ((*(vv).element(1_usize)).size()) as u64 };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_57);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_56,) => {
                (*__tmp_56).put(((*(vv).element(2_usize)).size()) as u64);
                &raw mut (*__tmp_56)
            }
        } as *mut Stream,)
        {
            (__tmp_55,) => {
                (*__tmp_55).put(*(*(vv).element(1_usize)).element(3_usize));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Log {
    pub out: Vec<libc::c_char>,
    pub n: i32,
    pub v: CxxVector<i32>,
}
impl Log {
    pub unsafe fn dash(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *mut Log;
        (*this).n.prefix_inc();
        __return.write(
            vec!['-' as libc::c_char; ((*this).n as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub unsafe fn copy(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const Log;
        __return.write(((*this).out).clone());
        return;
    }
    pub unsafe fn go(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Log;
        {
            temporary!(__tmp_58: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ((*this).out).append_chars(
                    (*temporary!(
                        __tmp_58,
                        Log::dash(LvalueRef::bind(this), &raw mut __tmp_58,)
                    ))
                    .chars(),
                );
            }
        };
        {
            temporary!(__tmp_60: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_59: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ((*this).out).append_chars(
                    (*temporary!(
                        __tmp_59 = {
                            let mut __s =
                                i32::format_into((*this).n, &mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>();
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_60,
                                    Log::copy(
                                        LvalueRef::bind((this).cast_const()),
                                        &raw mut __tmp_60,
                                    )
                                ))
                                .chars(),
                            );
                            __s
                        }
                    ))
                    .chars(),
                );
            }
        };
        {
            temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ((*this).out).append_chars(
                    (*temporary!(
                        __tmp_61,
                        Log::copy(LvalueRef::bind((this).cast_const()), &raw mut __tmp_61,)
                    ))
                    .chars(),
                );
            }
        };
        {
            temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ((*this).out).insert_chars(
                    0_usize,
                    (*temporary!(
                        __tmp_62,
                        Log::dash(LvalueRef::bind(this), &raw mut __tmp_62,)
                    ))
                    .chars(),
                );
            }
        };
        CxxVector::push_back(
            (&mut (*this).v).bind_lvalue(),
            ((((*this).v).size()).wrapping_add((*this).n as usize)) as i32,
        );
        {
            temporary!(__tmp_63: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
            CxxVector::insert(
                (&mut (*this).v).bind_lvalue(),
                (temporary!(
                    __tmp_63,
                    Constructor::construct(
                        &raw mut __tmp_63,
                        ((&mut (((*this).v).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((*temporary!(
                    __tmp_64,
                    Log::copy(LvalueRef::bind((this).cast_const()), &raw mut __tmp_64,)
                ))
                .len()
                    - 1) as i32,
            )
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Log>) {
        let _a0 = _a0.as_ptr() as *mut Log;
        (&raw mut (*this).out).write(std::mem::replace(&mut (*_a0).out, vec![0]));
        (&raw mut (*this).n).write((*_a0).n);
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).out).write(vec![0]);
        (&raw mut (*this).n).write(3);
        Constructor::construct(
            &raw mut (*this).v,
            (
                (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                    .bind_parameter_object(),
            ),
        );
    }
}
pub unsafe fn test_5_27() -> i32 {
    object!(w, Log::constructor_1());
    Log::go(LvalueRef::bind(&raw mut w));
    {
        temporary!(__tmp_65: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (w.out).append_chars(
                (*temporary!(
                    __tmp_65,
                    Log::copy(LvalueRef::bind(&raw const w), &raw mut __tmp_65,)
                ))
                .chars(),
            );
        }
    };
    let mut p: *mut Log = &mut w as *mut Log;
    {
        temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            ((*p).out).append_chars(
                (*temporary!(
                    __tmp_66,
                    Log::dash(LvalueRef::bind(&raw mut (*p)), &raw mut __tmp_66,)
                ))
                .chars(),
            );
        }
    };
    {
        match (match (match ({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w.out));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_69,) => {
                (*__tmp_69).put(((w.v).size()) as u64);
                &raw mut (*__tmp_69)
            }
        } as *mut Stream,)
        {
            (__tmp_68,) => {
                (*__tmp_68).put(*(w.v).element(0_usize));
                &raw mut (*__tmp_68)
            }
        } as *mut Stream,)
        {
            (__tmp_67,) => {
                (*__tmp_67).put(*(w.v).element(3_usize));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    return 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0_17();
    test_1_19();
    test_2_20();
    test_3_21();
    test_4_26();
    test_5_27();
    return 0;
}
pub unsafe fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_29(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_30(
    self_: LvalueRef<CxxAllocator<Node>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Node {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Node>;
    return <CxxAllocator<Node> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_31(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<i32> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_32(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_33(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_34(_a0: LvalueRef<Const<CxxAllocator<Node>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Node>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Node>() as u64) as usize;
}
pub unsafe fn allocator_max_size_35(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<i32>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<i32>>() as u64) as usize;
}
pub unsafe fn allocator_construct_36(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_37(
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
pub unsafe fn allocator_construct_39(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_40(
    _a0: LvalueRef<CxxAllocator<Node>>,
    mut object: *mut Node,
    args: LvalueRef<Const<Node>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Node>;
    let args = args.as_ptr() as *const Node;
    {
        let __p: *mut Node = (object as *mut ::libc::c_void).cast();
        Node::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_41(
    _a0: LvalueRef<CxxAllocator<Node>>,
    mut object: *mut Node,
    args: RvalueRef<Node>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Node>;
    let args = args.as_ptr() as *mut Node;
    {
        let __p: *mut Node = (object as *mut ::libc::c_void).cast();
        Node::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_42(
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
pub unsafe fn allocator_construct_43(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_construct_44(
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
pub unsafe fn allocator_destroy_45(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_46(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_47(_a0: LvalueRef<CxxAllocator<Node>>, mut object: *mut Node) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Node>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_48(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_operator_EqualEqual_49(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_50(
    _a0: LvalueRef<Const<CxxAllocator<Node>>>,
    _a1: LvalueRef<Const<CxxAllocator<Node>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Node>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Node>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_51(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn basic_string_construct_52(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*other).len() - 1) {
        std::process::abort();
    }
    __return .write ( { temporary!(__tmp_71: u64 = ZeroInitialization::zero_init());std::slice::from_raw_parts( (  * other   ).as_ptr() . offset ( ( pos ) as isize )  ,    ( { temporary!(__tmp_71 =   n as u64   );   * match ( & mut ((   ((  * other   ).len() - 1) as u64   ) . wrapping_sub (   pos as u64   ) ) as *const u64  ,) { (__tmp_70,) => { {let __a: *const _ =  & mut __tmp_71 ; let __b: *const _ =  __tmp_70  ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } }    } ) as usize    ).to_vec().iter().copied().chain(std::iter::once(0)).collect::<Vec<_>>() } ) ;
    return;
}
pub unsafe fn basic_string_append_25(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_72: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).append_chars(
                (*temporary!(
                    __tmp_72,
                    basic_string_construct_52(&raw mut __tmp_72, LvalueRef::bind(other), pos, n,)
                ))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_assign_23(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    return LvalueRef::bind({
        (*self_) = (*other).clone();
        &raw mut (*self_)
    });
}
pub unsafe fn basic_string_replace_24(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut count: usize,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    if (other) == ((self_).cast_const()) {
        let mut copy: Vec<libc::c_char> = (*other).clone();
        let _dtor_copy = DestroyGuard::new(&raw mut copy);
        return LvalueRef::bind({
            let mut __tmp_73 = { ((copy).as_mut_ptr()).cast_const() };
            {
                let __s = ::std::slice::from_raw_parts(__tmp_73, (copy).len() - 1).to_vec();
                (*self_).replace_chars(pos, count, &__s);
                &raw mut (*self_)
            }
        });
    }
    return LvalueRef::bind({
        let __s = ::std::slice::from_raw_parts((*other).as_ptr(), (*other).len() - 1).to_vec();
        (*self_).replace_chars(pos, count, &__s);
        &raw mut (*self_)
    });
}
pub unsafe fn basic_string_swap_22(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *mut Vec<libc::c_char>;
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Node::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Node::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {}
