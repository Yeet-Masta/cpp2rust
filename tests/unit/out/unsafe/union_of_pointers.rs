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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, J) ; type Pointer = *mut (Vec<libc::c_char>, J) ; type Reference = LvalueRef<(Vec<libc::c_char>, J) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, J) ; type Pointer = *const (Vec<libc::c_char>, J) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, J) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: u8,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_char__);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (*a).compare_chars((*b).chars()).is_lt();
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
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, J)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, J));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
    args: RvalueRef<(Vec<libc::c_char>, J)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, J));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_2(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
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
pub unsafe fn __cpp2rust_copied_3(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, J)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_4(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_5(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_6(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, J)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, J)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, J)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, J)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, J)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, J)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, J)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, J)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___J_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___J_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, J)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, J));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, J)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, J)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, J)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__  = ( * this ) . __node_ ; __cpp2rust_delete_2 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J____std_pair_const_std_basic_string_char___J___std_allocator_std_pair_const_std_basic_string_char___J___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, J)>>) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, J));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, J)>) {
        let args = (args.as_ptr() as *mut (Vec<libc::c_char>, J));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, J),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__>>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_8(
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
pub unsafe fn __cpp2rust_tree_previous_9(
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
pub unsafe fn __cpp2rust_tree_replace_10(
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
pub unsafe fn __cpp2rust_tree_rotate_left_11(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_10(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_12(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_10(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_13(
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
                __cpp2rust_tree_rotate_left_11(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_12(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_12(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_11(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, J)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_>
    {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_);
        (*this).__link_ = __cpp2rust_tree_next_8((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_);
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_8((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, J);
    type Pointer = *mut (Vec<libc::c_char>, J);
    type Reference = LvalueRef<(Vec<libc::c_char>, J)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_>,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, J);
    type Pointer = *const (Vec<libc::c_char>, J);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, J)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_14(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, J)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, J)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, J)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, J)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, J)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___class_J__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_3 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); __cpp2rust_delete_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, J)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, J)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_4 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_J_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, J) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___J_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_9 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___J_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_13 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___J_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___J_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_J__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___class_J__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, J) , mut last : *const (Vec<libc::c_char>, J) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_J__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_J__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, J) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, J) ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_J_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, J) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___J__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, J) ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, J)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, J)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, J)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, J)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, J)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, J)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_6 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___J__value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___J__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_> for std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ) } }
impl Downcast<std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_ ) -> *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___  { (derived_ptr!(__p, std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___, __base) as *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ ) } }
impl std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, J)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, J)> ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___J___std___cpp2rust_key_of_map_std_basic_string_char___J___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} }
pub type J_K = u32;
pub const J_K_N: J_K = 0;
pub const J_K_D: J_K = 1;
pub const J_K_S: J_K = 2;
pub const J_K_O: J_K = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_15 { pub d_ : f64 , pub s_ : *mut Vec<libc::c_char> , pub o_ : *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ , }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct J {
    k_: J_K,
    anon_15: anon_15,
}
impl J {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).k_).write(J_K_N);
        (&raw mut (*this).anon_15).write(anon_15 { d_: 0_f64 });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut i: i32) {
        (&raw mut (*this).k_).write(J_K_D);
        (&raw mut (*this).anon_15).write(anon_15 { d_: (i as f64) });
    }
    pub unsafe fn constructor_3(this: *mut Self, mut s: *const libc::c_char) {
        (&raw mut (*this).k_).write(J_K_S);
        (&raw mut (*this).anon_15).write(anon_15 {
            s_: (Box::leak(Box::new(
                std::slice::from_raw_parts(
                    (s),
                    (0..).take_while(|&i| *(s).add(i) != 0).count() + 1,
                )
                .to_vec(),
            )) as *mut Vec<libc::c_char>),
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        o: ParameterObject<std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ >,
    ) {
        let o = (o.as_ptr() as *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ );
        (&raw mut (*this).k_).write(J_K_O);
        (&raw mut (*this).anon_15).write(anon_15 { o_ : { let __p: *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___  = Box::leak(Box::new(<std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ >::zero_init())); std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___::constructor_4(__p, RvalueRef::bind(o )) ;
__p } } );
    }
    pub unsafe fn constructor_5(this: *mut Self, j: LvalueRef<Const<J>>) {
        let j = (j.as_ptr() as *const J);
        (&raw mut (*this).k_).write((*j).k_);
        (&raw mut (*this).anon_15).write(anon_15 { d_: 0_f64 });
        switch!(match ((*this).k_ as i32) {
            __v if __v == (J_K_S as i32) => {
                (*this).anon_15.s_ =
                    (Box::leak(Box::new((*(*j).anon_15.s_).clone())) as *mut Vec<libc::c_char>);
                break;
            }
            __v if __v == (J_K_O as i32) => {
                (*this).anon_15.o_ = {
                    let __p: *mut std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___  = Box::leak(Box::new(<std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ >::zero_init()));
                    std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___::constructor_3(__p, LvalueRef::bind(& ( * ( * j ) . anon_15 . o_ ) )) ;
                    __p
                };
                break;
            }
            _ => {
                (*this).anon_15.d_ = (*j).anon_15.d_;
            }
        });
    }
    pub unsafe fn k(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const J);
        return ((*this).k_ as i32);
    }
}
impl Destructible for J {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut J);
        if (((*this).k_ as i32) == (J_K_S as i32)) {
            {
                let __p = (*this).anon_15.s_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        } else if (((*this).k_ as i32) == (J_K_O as i32)) {
            {
                let __p = (*this).anon_15.o_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, J::constructor_3(c"x".as_ptr()));
    object!(b, J::constructor_5(LvalueRef::bind(&a)));
    {
        {
            let mut __tmp_4 = { J::k(LvalueRef::bind(&raw const b)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_4));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(c, (J), |c| {
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: [ (Vec<libc::c_char>, J) ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_6: CxxInitializerList<(Vec<libc::c_char>, J)> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___ = ZeroInitialization::zero_init());
        J::constructor_4(c, ParameterObject::bind(temporary!(__tmp_5, std_map_std_basic_string_char___J__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___J___::constructor_11(&raw mut __tmp_5, ParameterObject::bind(temporary!(__tmp_6 = CxxInitializerList::new(((temporary!(__tmp_7, { ( { temporary!(__tmp_8 = 1 ); pair_construct_16 ( &raw mut (*&raw mut __tmp_7)[0] , & std::mem::transmute(*b"a\0") , RvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ;
pair_construct_17 ( &raw mut (*&raw mut __tmp_7)[1] , & std::mem::transmute(*b"b\0") , & std::mem::transmute(*b"q\0") , ) ;
} )  as *const (Vec<libc::c_char>, J) )), 2) )) ) )) )
    });
    object!(d, J::constructor_5(LvalueRef::bind(&c)));
    {
        {
            let mut __tmp_9 = { J::k(LvalueRef::bind(&raw const d)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_9));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn pair_construct_16(
    __return: *mut (Vec<libc::c_char>, J),
    first: *const [libc::c_char; 2],
    second: RvalueRef<i32>,
) {
    let second = (second.as_ptr() as *mut i32);
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_10 = { (*first).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_10),
                (0..).take_while(|&i| *(__tmp_10).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        J::constructor_2(&raw mut (*__return).1, (*second));
    };
    return;
}
pub unsafe fn pair_construct_17(
    __return: *mut (Vec<libc::c_char>, J),
    first: *const [libc::c_char; 2],
    second: *const [libc::c_char; 2],
) {
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_11 = { (*first).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_11),
                (0..).take_while(|&i| *(__tmp_11).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        J::constructor_3(&raw mut (*__return).1, (*second).as_ptr());
    };
    return;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, J)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, J)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, J))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for J {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        J::constructor_5(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for J {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        J::constructor_5(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___J___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
