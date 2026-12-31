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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Option_) ; type Pointer = *mut (Vec<libc::c_char>, Option_) ; type Reference = LvalueRef<(Vec<libc::c_char>, Option_) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Option_) ; type Pointer = *const (Vec<libc::c_char>, Option_) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Option_) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, Option_)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, Option_));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
    args: RvalueRef<(Vec<libc::c_char>, Option_)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, Option_));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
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
    __return: *mut CxxAllocator<(Vec<libc::c_char>, Option_)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Option_)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Option_)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Option_)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Option_)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Option_)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Option_)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Option_)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Option_)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___Option_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___Option_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, Option_)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, Option_));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, Option_)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, Option_)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, Option_)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option____std_pair_const_std_basic_string_char___Option___std_allocator_std_pair_const_std_basic_string_char___Option___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, Option_)>>,
    ) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, Option_));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, Option_)>) {
        let args = (args.as_ptr() as *mut (Vec<libc::c_char>, Option_));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = (key.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut (*key)), vec![0]));
            Option_::constructor_1(&raw mut (*&raw mut (*this).value).1);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, Option_),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__);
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, Option_)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut (Vec<libc::c_char>, Option_) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__))
            .value as *mut (Vec<libc::c_char>, Option_));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_,
    > {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ );
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, Option_);
    type Pointer = *mut (Vec<libc::c_char>, Option_);
    type Reference = LvalueRef<(Vec<libc::c_char>, Option_)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_,
            >,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, Option_);
    type Pointer = *const (Vec<libc::c_char>, Option_);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, Option_)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_15(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, Option_)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, Option_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Option_)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___struct_Option_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Option_) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___Option_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___struct_Option__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___struct_Option__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, Option_) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, Option_) ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___struct_Option_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, Option_) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, Option_) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Option_)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, Option_)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, Option_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Option_)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Option_)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, Option_)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___Option__value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___Option__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_> for std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ) } }
impl Downcast<std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_ ) -> *mut std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___  { (derived_ptr!(__p, std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___, __base) as *mut std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ ) } }
impl std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<Option_ > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_3, std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Option__  = ( { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Option___std___cpp2rust_key_of_map_std_basic_string_char___Option___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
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
pub struct std_default_delete_Value_ {
    __empty: u8,
}
impl std_default_delete_Value_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Value_) {
        let this = (this.as_ptr() as *const std_default_delete_Value_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Value_>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut Value_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Rc_ {
    __empty: u8,
}
impl std_default_delete_Rc_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Rc_) {
        let this = (this.as_ptr() as *const std_default_delete_Rc_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Rc_>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base) as *mut Value_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_ {
    pub pointer_: *mut Rc_,
}
impl std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Rc_) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Rc_) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_);
        let mut deleter: std_default_delete_Rc_ = <std_default_delete_Rc_>::default();
        std_default_delete_Rc_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Value_,
        _a1: LvalueRef<std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    pub pointer_: *mut Value_,
}
impl std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Value_) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_);
        let mut deleter: std_default_delete_Value_ = <std_default_delete_Value_>::default();
        std_default_delete_Value_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Value__std_default_delete_Value__ {
    pub unsafe fn constructor_7_1(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Rc__std_default_delete_Rc__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Rc__std_default_delete_Rc__);
        std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_::constructor_4_1(
            &raw mut (*this).data_,
            (base_ptr!(
                std_unique_ptr_Rc__std_default_delete_Rc__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Value_),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Value__std_default_delete_Value__ {
    data_: std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_,
}
impl std_unique_ptr_Value__std_default_delete_Value__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Value_ {
        let this = (this.as_ptr() as *const std_unique_ptr_Value__std_default_delete_Value__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Value__std_default_delete_Value__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Value__std_default_delete_Value__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Value_ = (*this).data_.pointer_;
                std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Rc__std_default_delete_Rc__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Rc_) {
        std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Rc__std_default_delete_Rc__ {
    data_: std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_,
}
impl std_unique_ptr_Rc__std_default_delete_Rc__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Rc_ {
        let this = (this.as_ptr() as *mut std_unique_ptr_Rc__std_default_delete_Rc__);
        let mut p: *mut Rc_ = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Rc__std_default_delete_Rc__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Rc__std_default_delete_Rc__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Rc_ = (*this).data_.pointer_;
                std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_16(__return: *mut std_unique_ptr_Rc__std_default_delete_Rc__) {
    std_unique_ptr_Rc__std_default_delete_Rc__::constructor_3_1(__return, {
        let __p: *mut Rc_ = Box::leak(Box::new(<Rc_>::zero_init()));
        Rc_::constructor_1(__p);
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Vec_ {
    pub x: f32,
    pub y: f32,
}
impl Vec_ {
    pub unsafe fn constructor_1(this: *mut Self, mut a: f32, mut b: f32) {
        (&raw mut (*this).x).write(a);
        (&raw mut (*this).y).write(b);
    }
    pub unsafe fn operator_add(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Vec_>>) -> Vec_ {
        let this = (this.as_ptr() as *const Vec_);
        let o = (o.as_ptr() as *const Vec_);
        return {
            let mut __v: Vec_ = ZeroInitialization::zero_init();
            Vec_::constructor_1(
                &raw mut __v,
                (((*this).x) + ((*o).x)),
                (((*this).y) + ((*o).y)),
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Box_ {
    pub lo: Vec_,
    pub hi: Vec_,
    pub n: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Option_ {
    pub name: Vec<libc::c_char>,
    pub v: i32,
}
impl Option_ {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Option_>) {
        let _a0 = (_a0.as_ptr() as *mut Option_);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*_a0).name), vec![0]));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).name).write(vec![0]);
        (&raw mut (*this).v).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct String_ {
    s: Vec<libc::c_char>,
}
impl String_ {
    pub unsafe fn constructor_1(this: *mut Self, mut c: *const libc::c_char) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts((c), (0..).take_while(|&i| *(c).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn c(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const String_);
        return ((*this).s).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<String_>) {
        let _a0 = (_a0.as_ptr() as *mut String_);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*_a0).s), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Ptr_ {
    pub p: *mut i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Value_ {
    pub __vptr: VPtr<Value__VTable>,
    pub v: i32,
}
pub struct Value__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Value_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Value_),
    pub __destroy: unsafe fn(*mut Value_),
    pub get: unsafe fn(LvalueRef<Value_>) -> i32,
}
impl Value_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Value_>(c"5Value"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe { Value_::get(LvalueRef::bind((__this.as_ptr() as *mut Value_))) },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Value_>) -> i32 {
        let __f = (*(this.as_ptr() as *mut Value_)).__vptr.get().get;
        __f(this)
    }
}
impl Polymorphic for Value_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Value_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Value_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Value_ {
    unsafe fn delete_virtual(__p: *mut Value_) {
        let __p = (__p as *mut Value_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Value_ {
    unsafe fn destroy_virtual(this: LvalueRef<Value_>) {
        let __p = (this.as_ptr() as *mut Value_);
        let __p = (__p as *mut Value_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Value_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Value_);
        return (*this).v;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = (_a0.as_ptr() as *const Value_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
        (&raw mut (*this).v).write(0_i32);
    }
}
impl Destructible for Value_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Value_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Rc_ {
    pub __base: Value_,
}
impl Rc_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Rc_>(c"2Rc"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Rc_, __base) as *mut Rc_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Rc_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
                return (base_ptr!(__p, __base) as *mut Value_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Rc_, __base) as *mut Rc_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Rc_, __base) as *mut Rc_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            Rc_::get(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut Value_), Rc_, __base) as *mut Rc_),
            ))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Rc_>) -> i32 {
        Value_::get_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut Rc_), __base) as *mut Value_),
        ))
    }
}
impl Upcast<Value_> for Rc_ {
    unsafe fn upcast(__p: *mut Rc_) -> *mut Value_ {
        (base_ptr!(__p, __base) as *mut Value_)
    }
}
impl Downcast<Rc_> for Value_ {
    unsafe fn downcast(__p: *mut Value_) -> *mut Rc_ {
        (derived_ptr!(__p, Rc_, __base) as *mut Rc_)
    }
}
impl Polymorphic for Rc_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Rc_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Value_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Rc_ {
    unsafe fn delete_virtual(__p: *mut Rc_) {
        let __p = (base_ptr!(__p, __base) as *mut Value_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Rc_ {
    unsafe fn destroy_virtual(this: LvalueRef<Rc_>) {
        let __p = (this.as_ptr() as *mut Rc_);
        let __p = (base_ptr!(__p, __base) as *mut Value_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Rc_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Rc_);
        return 9;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Rc_>>) {
        let _a0 = (_a0.as_ptr() as *const Rc_);
        Value_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Rc_>) {
        let _a0 = (_a0.as_ptr() as *mut Rc_);
        Value_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Value_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Iterator_ {
    pub i: i32,
}
impl Iterator_ {
    pub unsafe fn next(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut Iterator_);
        return (((*this).i.postfix_inc()) < (3));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Constructor_ {
    pub k: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Result_ {
    pub ok: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Some_ {
    pub s: i32,
}
pub type Default_ = u32;
pub const Default__None: Default_ = 0;
pub const Default__Ok: Default_ = 1;
pub const Default__Err: Default_ = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Write_ {
    pub w: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Clone_ {
    __empty: u8,
}
impl Clone_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Clone_>>) {
        let _a0 = (_a0.as_ptr() as *const Clone_);
        (&raw mut (*this).__empty).write(0);
        libc::printf(c"cc ".as_ptr() as *const libc::c_char);
    }
}
impl Default for Clone_ {
    fn default() -> Self {
        unsafe { Clone_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Drop_ {
    __empty: u8,
}
impl Destructible for Drop_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Drop_);
        libc::printf(c"~Drop ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct UniquePtr_int_ {
    pub t: *mut i32,
}
impl UniquePtr_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut t: *mut i32) {
        (&raw mut (*this).t).write(t);
    }
}
impl Destructible for UniquePtr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut UniquePtr_int_);
        {
            let __p = (*this).t;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Vec_>), |v| Constructor::construct((v), ()));
    {
        temporary!(__tmp_5: Vec_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: Vec_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            ({
                let __object =
                    &(*(temporary!(__tmp_5, Vec_::constructor_1(&raw mut __tmp_5, 1_f32, 2_f32))));
                temporary!(__tmp_6, Vec_::constructor_1(&raw mut __tmp_6, 3_f32, 4_f32));
                Vec_::operator_add(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_6))
            }),
        )
    };
    object!(b, (Box_), |b| {
        Vec_::constructor_1(&raw mut (*b).lo, 0_f32, 0_f32);
        Vec_::constructor_1(&raw mut (*b).hi, 1_f32, 1_f32);
        (&raw mut (*b).n).write(3);
    });
    let mut o: Option_ = Option_ {
        name: std::slice::from_raw_parts(
            (c"n".as_ptr()),
            (0..).take_while(|&i| *(c"n".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        v: 4,
    };
    let _dtor_o = DestroyGuard::new(&raw mut o);
    object!(s, String_::constructor_1(c"str".as_ptr()));
    let mut k: i32 = 5;
    let mut p: Ptr_ = Ptr_ {
        p: (&mut k as *mut i32),
    };
    (*p.p) = 6;
    object!(r, (std_unique_ptr_Value__std_default_delete_Value__), |r| {
        temporary!(__tmp_7: std_unique_ptr_Rc__std_default_delete_Rc__ = ZeroInitialization::zero_init());
        std_unique_ptr_Value__std_default_delete_Value__::constructor_7_1(
            r,
            RvalueRef::bind(temporary!(__tmp_7, make_unique_16(&raw mut __tmp_7,))),
        )
    });
    let mut it: Iterator_ = Iterator_ { i: 0 };
    let mut c: i32 = 0;
    'loop_: while Iterator_::next(LvalueRef::bind(&raw mut it)) {
        c.postfix_inc();
    }
    let mut q: Constructor_ = Constructor_ { k: 1 };
    let mut res: Result_ = Result_ { ok: 2 };
    let mut so: Some_ = Some_ { s: 3 };
    let mut d: Default_ = Default__Err;
    let mut w: Write_ = Write_ { w: 4 };
    let mut c1: Clone_ = <Clone_>::default();
    object!(c2, Clone_::constructor_2(LvalueRef::bind(&c1)));
    let mut dd: Drop_ = <Drop_>::default();
    let _dtor_dd = DestroyGuard::new(&raw mut dd);
    object!(
        u,
        UniquePtr_int_::constructor_1((Box::leak(Box::new(8)) as *mut i32))
    );
    object!(m, std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___::constructor_1());
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assign!(( * ((( { temporary!(__tmp_8 = std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ).as_ptr() as *mut Option_ ) )  = o )
    };
    {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %g %d %s%d %s %d %d %d %d %d %d %d %d %d %d\n" .as_ptr() as *const libc::c_char , ( (v ).size() ) , ( ( (*(v ).element((0_usize ))) . y as f64 ) ) , ( b . n ) , ( (( * ((( { temporary!(__tmp_9 = std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___Option__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___Option___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_9 ) , ) } ) ).as_ptr() as *mut Option_ ) ) . name ).as_ptr() ) , ( o . v ) , ( String_::c ( LvalueRef::bind(&raw const s ) , ) ) , ( k ) , ( Value_::get_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_Value__std_default_delete_Value__ :: operator_arrow ( LvalueRef::bind(&raw const r ) , ) ) ) , ) ) , ( c ) , ( q . k ) , ( res . ok ) , ( so . s ) , ( ( d as i32 ) ) , ( w . w ) , ( ( * u . t ) ) , ( ( Default__None as i32 ) ) , )
    };
    0
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Option_)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, Option_)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, Option_))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Option_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Option_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Option_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Vec_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Option___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl MoveAssignable for std_unique_ptr_Rc__std_default_delete_Rc__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Rc__std_default_delete_Rc__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Value__std_default_delete_Value__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Value__std_default_delete_Value__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
