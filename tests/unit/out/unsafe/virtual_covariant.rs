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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, *mut Node);
    type Pointer = *mut (i32, *mut Node);
    type Reference = LvalueRef<(i32, *mut Node)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, *mut Node);
    type Pointer = *const (i32, *mut Node);
    type Reference = LvalueRef<Const<(i32, *mut Node)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
    args: LvalueRef<Const<(i32, *mut Node)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    let args = (args.as_ptr() as *const (i32, *mut Node));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
    args: RvalueRef<(i32, *mut Node)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    let args = (args.as_ptr() as *mut (i32, *mut Node));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_4(
    __return: *mut CxxAllocator<(i32, *mut Node)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(i32, *mut Node)>>,
    other: LvalueRef<CxxAllocator<(i32, *mut Node)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, *mut Node)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, *mut Node)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(i32, *mut Node)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, *mut Node)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, *mut Node)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, *mut Node)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__Node_ptr_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__Node_ptr_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, *mut Node)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, *mut Node));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
    pub __allocator_: *mut CxxAllocator<(i32, *mut Node)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, *mut Node)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, *mut Node)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Node_ptr____std_pair_const_int__Node_ptr___std_allocator_std_pair_const_int__Node_ptr___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, *mut Node)>>) {
        let args = (args.as_ptr() as *const (i32, *mut Node));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, *mut Node)>) {
        let args = (args.as_ptr() as *mut (i32, *mut Node));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(std::ptr::null_mut());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, *mut Node),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__)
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, *mut Node)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, *mut Node) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__))
            .value as *mut (i32, *mut Node));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_);
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, *mut Node);
    type Pointer = *mut (i32, *mut Node);
    type Reference = LvalueRef<(i32, *mut Node)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, *mut Node);
    type Pointer = *const (i32, *mut Node);
    type Reference = LvalueRef<Const<(i32, *mut Node)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_>>,
) -> bool {
    let a =
        (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_);
    let b =
        (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, *mut Node)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); if ( { let _a: *const CxxAllocator<(i32, *mut Node)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, *mut Node)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__  = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__new_75_struct_std_pair_const_int__struct_Node_ptr_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, *mut Node) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Node_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__new_75_const_struct_std_pair_const_int__struct_Node_ptr__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_Node_ptr__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, *mut Node) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let args = (args.as_ptr() as *const (i32, *mut Node) ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_Node_ptr_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, *mut Node) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let args = (args.as_ptr() as *mut (i32, *mut Node) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, *mut Node)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, *mut Node)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, *mut Node)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, *mut Node)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, *mut Node)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, *mut Node)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__Node_ptr__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Node_ptr__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_> for std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ { unsafe fn upcast(__p: *mut std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ) } }
impl Downcast<std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___> for std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_ ) -> *mut std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___  { (derived_ptr!(__p, std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___, __base) as *mut std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ ) } }
impl std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(
        this: LvalueRef<Self>,
        key: RvalueRef<i32>,
    ) -> LvalueRef<*mut Node> {
        let this = (this.as_ptr() as *mut std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ );
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_3, std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ );
        std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ );
        std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ );
        let key = (key.as_ptr() as *mut i32);
        std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ );
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Node_ptr__  = ( { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Node_ptr___std___cpp2rust_key_of_map_int__Node_ptr___std_less_int___std_allocator_std_pair_const_int__Node_ptr____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Node {
    pub __vptr: VPtr<Node_VTable>,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Node, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Node),
    pub __destroy: unsafe fn(*mut Node),
    pub eval: unsafe fn(LvalueRef<Const<Node>>) -> i32,
    pub clone: unsafe fn(LvalueRef<Const<Node>>) -> *mut Node,
    pub label: unsafe fn(LvalueRef<Const<Node>>) -> LvalueRef<Const<Vec<libc::c_char>>>,
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        eval: |__this| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        label: |__this| unsafe { Node::label(LvalueRef::bind((__this.as_ptr() as *const Node))) },
    };
    pub unsafe fn eval_virtual(this: LvalueRef<Const<Node>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().eval;
        __f(this)
    }
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Node>>) -> *mut Node {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().clone;
        __f(this)
    }
    pub unsafe fn label_virtual(
        this: LvalueRef<Const<Node>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().label;
        __f(this)
    }
}
impl Polymorphic for Node {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Node) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Node);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Node {
    unsafe fn delete_virtual(__p: *mut Node) {
        let __p = (__p as *mut Node);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Node {
    unsafe fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = (this.as_ptr() as *mut Node);
        let __p = (__p as *mut Node);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub unsafe fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Node);
        libcc2rs::LazyStatic::get(&raw mut s_16);
        return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut s_16)));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = (_a0.as_ptr() as *const Node);
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
}
impl Destructible for Node {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Node);
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut s_16: libcc2rs::LazyStatic<Vec<libc::c_char>> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: Vec<libc::c_char> = std::slice::from_raw_parts(
            (c"node".as_ptr()),
            (0..)
                .take_while(|&i| *(c"node".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                &raw mut s_16,
            )))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Num {
    pub __base: Node,
    pub v: i32,
}
impl Num {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Num>(c"3Num"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Num, __base) as *mut Num);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Num>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return (base_ptr!(__p, __base) as *mut Node).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Num, __base) as *mut Num);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Num, __base) as *mut Num);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this| unsafe {
            Num::eval(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Num, __base) as *const Num),
            ))
        },
        clone: |__this| unsafe {
            let __r = Num::clone(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Num, __base) as *const Num),
            ));
            (base_ptr!(__r, __base) as *mut Node)
        },
        label: |__this| unsafe { Node::label(LvalueRef::bind((__this.as_ptr() as *const Node))) },
    };
    pub unsafe fn eval_virtual(this: LvalueRef<Const<Num>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Num), __base) as *const Node),
        ))
    }
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Num>>) -> *mut Num {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Num), __base) as *const Node),
        ));
        (derived_ptr!(__r, Num, __base) as *mut Num)
    }
}
impl Upcast<Node> for Num {
    unsafe fn upcast(__p: *mut Num) -> *mut Node {
        (base_ptr!(__p, __base) as *mut Node)
    }
}
impl Downcast<Num> for Node {
    unsafe fn downcast(__p: *mut Node) -> *mut Num {
        (derived_ptr!(__p, Num, __base) as *mut Num)
    }
}
impl Polymorphic for Num {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Num) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Num {
    unsafe fn delete_virtual(__p: *mut Num) {
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Num {
    unsafe fn destroy_virtual(this: LvalueRef<Num>) {
        let __p = (this.as_ptr() as *mut Num);
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Num {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Num);
        return (*this).v;
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut Num {
        let this = (this.as_ptr() as *const Num);
        return {
            let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
            Num::constructor_1(__p, (*this).v);
            __p
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Num>>) {
        let _a0 = (_a0.as_ptr() as *const Num);
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Num>) {
        let _a0 = (_a0.as_ptr() as *mut Num);
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Bin {
    pub __base: Node,
    pub l: *mut Node,
    pub r: *mut Node,
    pub op: libc::c_char,
    pub lab: Vec<libc::c_char>,
}
impl Bin {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Bin>(c"3Bin"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Bin, __base) as *mut Bin);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Bin>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return (base_ptr!(__p, __base) as *mut Node).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Bin, __base) as *mut Bin);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Bin, __base) as *mut Bin);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this| unsafe {
            Bin::eval(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Bin, __base) as *const Bin),
            ))
        },
        clone: |__this| unsafe {
            let __r = Bin::clone(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Bin, __base) as *const Bin),
            ));
            (base_ptr!(__r, __base) as *mut Node)
        },
        label: |__this| unsafe {
            Bin::label(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Bin, __base) as *const Bin),
            ))
        },
    };
    pub unsafe fn eval_virtual(this: LvalueRef<Const<Bin>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Bin), __base) as *const Node),
        ))
    }
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Bin>>) -> *mut Bin {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Bin), __base) as *const Node),
        ));
        (derived_ptr!(__r, Bin, __base) as *mut Bin)
    }
    pub unsafe fn label_virtual(
        this: LvalueRef<Const<Bin>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        Node::label_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Bin), __base) as *const Node),
        ))
    }
}
impl Upcast<Node> for Bin {
    unsafe fn upcast(__p: *mut Bin) -> *mut Node {
        (base_ptr!(__p, __base) as *mut Node)
    }
}
impl Downcast<Bin> for Node {
    unsafe fn downcast(__p: *mut Node) -> *mut Bin {
        (derived_ptr!(__p, Bin, __base) as *mut Bin)
    }
}
impl Polymorphic for Bin {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Bin) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Bin {
    unsafe fn delete_virtual(__p: *mut Bin) {
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Bin {
    unsafe fn destroy_virtual(this: LvalueRef<Bin>) {
        let __p = (this.as_ptr() as *mut Bin);
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Bin {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut o: libc::c_char,
        mut a: *mut Node,
        mut b: *mut Node,
    ) {
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bin::__VTABLE_0));
        (&raw mut (*this).l).write(a);
        (&raw mut (*this).r).write(b);
        (&raw mut (*this).op).write(o);
        (&raw mut (*this).lab).write(
            std::slice::from_raw_parts(
                (c"bin".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"bin".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Bin);
        'switch: {
            match { ((*this).op as i32) } {
                __v if __v == (('+' as libc::c_char) as i32) => {
                    return ((Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).l).cast_const()),
                    ))) + (Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).r).cast_const()),
                    ))));
                }
                __v if __v == (('*' as libc::c_char) as i32) => {
                    return ((Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).l).cast_const()),
                    ))) * (Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).r).cast_const()),
                    ))));
                }
                _ => {
                    return 0;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut Bin {
        let this = (this.as_ptr() as *const Bin);
        return {
            let __p: *mut Bin = Box::leak(Box::new(<Bin>::zero_init()));
            Bin::constructor_1(
                __p,
                (*this).op,
                Node::clone_virtual(LvalueRef::bind(&raw const (*((*this).l).cast_const()))),
                Node::clone_virtual(LvalueRef::bind(&raw const (*((*this).r).cast_const()))),
            );
            __p
        };
    }
    pub unsafe fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Bin);
        return LvalueRef::bind(&(*this).lab);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Bin>>) {
        let _a0 = (_a0.as_ptr() as *const Bin);
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bin::__VTABLE_0));
        (&raw mut (*this).l).write((*_a0).l);
        (&raw mut (*this).r).write((*_a0).r);
        (&raw mut (*this).op).write((*_a0).op);
        (&raw mut (*this).lab).write(((*_a0).lab).clone());
    }
}
impl Destructible for Bin {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Bin);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bin::__VTABLE_0));
        {
            let __p = (*this).l;
            if !__p.is_null() {
                let __p = (__p as *mut Node);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        {
            let __p = (*this).r;
            if !__p.is_null() {
                let __p = (__p as *mut Node);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).lab));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct CRTP_I1_ {
    __empty: u8,
}
impl CRTP_I1_ {
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut CRTP_I1_);
        return ((I1::impl_(LvalueRef::bind(
            &raw mut (*(derived_ptr!(this, I1, __base) as *mut I1)),
        ))) + (1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct I1 {
    pub __base: CRTP_I1_,
    pub x: i32,
}
impl Upcast<CRTP_I1_> for I1 {
    unsafe fn upcast(__p: *mut I1) -> *mut CRTP_I1_ {
        (base_ptr!(__p, __base) as *mut CRTP_I1_)
    }
}
impl Downcast<I1> for CRTP_I1_ {
    unsafe fn downcast(__p: *mut CRTP_I1_) -> *mut I1 {
        (derived_ptr!(__p, I1, __base) as *mut I1)
    }
}
impl I1 {
    pub unsafe fn impl_(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut I1);
        return (((*this).x) * ((*this).x));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for I1 {
    fn default() -> Self {
        unsafe {
            I1 {
                __base: <CRTP_I1_>::default(),
                x: 4,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Handler_int_ {
    pub __vptr: VPtr<Handler_int__VTable>,
}
pub struct Handler_int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Handler_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Handler_int_),
    pub __destroy: unsafe fn(*mut Handler_int_),
    pub handle: unsafe fn(LvalueRef<Handler_int_>, i32) -> i32,
}
impl Handler_int_ {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Handler_int_>(c"7HandlerIiE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        handle: |__this, __a0| unsafe {
            Handler_int_::handle(
                LvalueRef::bind((__this.as_ptr() as *mut Handler_int_)),
                __a0,
            )
        },
    };
    pub unsafe fn handle_virtual(this: LvalueRef<Handler_int_>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut Handler_int_)).__vptr.get().handle;
        __f(this, __a0)
    }
}
impl Polymorphic for Handler_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Handler_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Handler_int_ {
    unsafe fn delete_virtual(__p: *mut Handler_int_) {
        let __p = (__p as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Handler_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<Handler_int_>) {
        let __p = (this.as_ptr() as *mut Handler_int_);
        let __p = (__p as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Handler_int_ {
    pub unsafe fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = (this.as_ptr() as *mut Handler_int_);
        return t;
    }
    pub unsafe fn run(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = (this.as_ptr() as *mut Handler_int_);
        return ((Handler_int_::handle_virtual(LvalueRef::bind(this), t))
            + (Handler_int_::handle_virtual(LvalueRef::bind(this), t)));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Handler_int_>>) {
        let _a0 = (_a0.as_ptr() as *const Handler_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Handler_std_basic_string_char__ {
    pub __vptr: VPtr<Handler_std_basic_string_char___VTable>,
}
pub struct Handler_std_basic_string_char___VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Handler_std_basic_string_char__, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Handler_std_basic_string_char__),
    pub __destroy: unsafe fn(*mut Handler_std_basic_string_char__),
    pub handle: unsafe fn(
        LvalueRef<Handler_std_basic_string_char__>,
        *mut Vec<libc::c_char>,
        ParameterObject<Vec<libc::c_char>>,
    ),
}
impl Handler_std_basic_string_char__ {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Handler_std_basic_string_char__>(
                c"7HandlerINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = __this;
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = __this;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            handle: |__this, __a0, __a1| unsafe {
                Handler_std_basic_string_char__::handle(
                    LvalueRef::bind((__this.as_ptr() as *mut Handler_std_basic_string_char__)),
                    __a0,
                    __a1,
                )
            },
        };
    pub unsafe fn handle_virtual(
        this: LvalueRef<Handler_std_basic_string_char__>,
        __a0: *mut Vec<libc::c_char>,
        __a1: ParameterObject<Vec<libc::c_char>>,
    ) {
        let __f = (*(this.as_ptr() as *mut Handler_std_basic_string_char__))
            .__vptr
            .get()
            .handle;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Handler_std_basic_string_char__ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Handler_std_basic_string_char__) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Handler_std_basic_string_char__ {
    unsafe fn delete_virtual(__p: *mut Handler_std_basic_string_char__) {
        let __p = (__p as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Handler_std_basic_string_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<Handler_std_basic_string_char__>) {
        let __p = (this.as_ptr() as *mut Handler_std_basic_string_char__);
        let __p = (__p as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Handler_std_basic_string_char__ {
    pub unsafe fn handle(
        this: LvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        t: ParameterObject<Vec<libc::c_char>>,
    ) {
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr() as *mut Handler_std_basic_string_char__);
        __return.write(std::mem::replace((&mut (*t)), vec![0]));
        return;
    }
    pub unsafe fn run(
        this: LvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        t: ParameterObject<Vec<libc::c_char>>,
    ) {
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr() as *mut Handler_std_basic_string_char__);
        __return.write({
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s = ({
                    let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                    ({
                        temporary!(__tmp_5 = (*t).clone());
                        Handler_std_basic_string_char__::handle_virtual(
                            LvalueRef::bind(this),
                            &raw mut __v,
                            ParameterObject::bind(&mut __tmp_5),
                        )
                    });
                    __v
                });
                __s.append_chars(
                    (*temporary!(
                        __tmp_6,
                        ({
                            temporary!(__tmp_7 = (*t).clone());
                            Handler_std_basic_string_char__::handle_virtual(
                                LvalueRef::bind(this),
                                &raw mut __tmp_6,
                                ParameterObject::bind(&mut __tmp_7),
                            )
                        })
                    ))
                    .chars(),
                );
                __s
            }
        });
        return;
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<Handler_std_basic_string_char__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Handler_std_basic_string_char__);
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Dbl {
    pub __base: Handler_int_,
}
impl Dbl {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Dbl>(c"3Dbl"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Dbl, __base) as *mut Dbl);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Dbl>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return (base_ptr!(__p, __base) as *mut Handler_int_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Dbl, __base) as *mut Dbl);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Dbl, __base) as *mut Dbl);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        handle: |__this, __a0| unsafe {
            Dbl::handle(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Handler_int_), Dbl, __base) as *mut Dbl),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn handle_virtual(this: LvalueRef<Dbl>, __a0: i32) -> i32 {
        Handler_int_::handle_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Dbl), __base) as *mut Handler_int_)),
            __a0,
        )
    }
}
impl Upcast<Handler_int_> for Dbl {
    unsafe fn upcast(__p: *mut Dbl) -> *mut Handler_int_ {
        (base_ptr!(__p, __base) as *mut Handler_int_)
    }
}
impl Downcast<Dbl> for Handler_int_ {
    unsafe fn downcast(__p: *mut Handler_int_) -> *mut Dbl {
        (derived_ptr!(__p, Dbl, __base) as *mut Dbl)
    }
}
impl Polymorphic for Dbl {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Dbl) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Dbl {
    unsafe fn delete_virtual(__p: *mut Dbl) {
        let __p = (base_ptr!(__p, __base) as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Dbl {
    unsafe fn destroy_virtual(this: LvalueRef<Dbl>) {
        let __p = (this.as_ptr() as *mut Dbl);
        let __p = (base_ptr!(__p, __base) as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Dbl {
    pub unsafe fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = (this.as_ptr() as *mut Dbl);
        return ((2) * (t));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Dbl>>) {
        let _a0 = (_a0.as_ptr() as *const Dbl);
        Handler_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Dbl>) {
        let _a0 = (_a0.as_ptr() as *mut Dbl);
        Handler_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Handler_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Cat {
    pub __base: Handler_std_basic_string_char__,
}
impl Cat {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Cat>(c"3Cat"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<Cat>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__).cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            handle: |__this, __a0, __a1| unsafe {
                Cat::handle(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr() as *mut Handler_std_basic_string_char__),
                            Cat,
                            __base
                        ) as *mut Cat),
                    ),
                    __a0,
                    __a1,
                )
            },
        };
    pub unsafe fn handle_virtual(
        this: LvalueRef<Cat>,
        __a0: *mut Vec<libc::c_char>,
        __a1: ParameterObject<Vec<libc::c_char>>,
    ) {
        Handler_std_basic_string_char__::handle_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut Cat), __base)
                    as *mut Handler_std_basic_string_char__),
            ),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Handler_std_basic_string_char__> for Cat {
    unsafe fn upcast(__p: *mut Cat) -> *mut Handler_std_basic_string_char__ {
        (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__)
    }
}
impl Downcast<Cat> for Handler_std_basic_string_char__ {
    unsafe fn downcast(__p: *mut Handler_std_basic_string_char__) -> *mut Cat {
        (derived_ptr!(__p, Cat, __base) as *mut Cat)
    }
}
impl Polymorphic for Cat {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Cat) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Cat {
    unsafe fn delete_virtual(__p: *mut Cat) {
        let __p = (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Cat {
    unsafe fn destroy_virtual(this: LvalueRef<Cat>) {
        let __p = (this.as_ptr() as *mut Cat);
        let __p = (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Cat {
    pub unsafe fn handle(
        this: LvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        t: ParameterObject<Vec<libc::c_char>>,
    ) {
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr() as *mut Cat);
        __return.write({
            let mut __tmp2 = ((*t).clone());
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                (c"!".as_ptr()),
                (0..).position(|i| *(c"!".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        });
        return;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Cat>>) {
        let _a0 = (_a0.as_ptr() as *const Cat);
        Handler_std_basic_string_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Cat>) {
        let _a0 = (_a0.as_ptr() as *mut Cat);
        Handler_std_basic_string_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Handler_std_basic_string_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Cmp {
    pub __vptr: VPtr<Cmp_VTable>,
}
pub struct Cmp_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Cmp, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Cmp),
    pub __destroy: unsafe fn(*mut Cmp),
    pub operator_call: unsafe fn(LvalueRef<Const<Cmp>>, i32, i32) -> bool,
}
impl Cmp {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Cmp>(c"3Cmp"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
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
        operator_call: |__this, __a0, __a1| unsafe {
            Cmp::operator_call(LvalueRef::bind((__this.as_ptr() as *const Cmp)), __a0, __a1)
        },
    };
    pub unsafe fn operator_call_virtual(this: LvalueRef<Const<Cmp>>, __a0: i32, __a1: i32) -> bool {
        let __f = (*(this.as_ptr() as *const Cmp)).__vptr.get().operator_call;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Cmp {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Cmp) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Cmp);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Cmp {
    unsafe fn delete_virtual(__p: *mut Cmp) {
        let __p = (__p as *mut Cmp);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Cmp {
    unsafe fn destroy_virtual(this: LvalueRef<Cmp>) {
        let __p = (this.as_ptr() as *mut Cmp);
        let __p = (__p as *mut Cmp);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Cmp {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = (this.as_ptr() as *const Cmp);
        return ((a) < (b));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Cmp>>) {
        let _a0 = (_a0.as_ptr() as *const Cmp);
        (&raw mut (*this).__vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
}
impl Destructible for Cmp {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Cmp);
        (&raw mut (*this).__vptr).write(VPtr::new(&Cmp::__VTABLE_0));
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
pub struct Rev {
    pub __base: Cmp,
}
impl Rev {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Rev>(c"3Rev"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Rev, __base) as *mut Rev);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Rev>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
                return (base_ptr!(__p, __base) as *mut Cmp).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Rev, __base) as *mut Rev);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Rev, __base) as *mut Rev);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        operator_call: |__this, __a0, __a1| unsafe {
            Rev::operator_call(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const Cmp), Rev, __base) as *const Rev),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn operator_call_virtual(this: LvalueRef<Const<Rev>>, __a0: i32, __a1: i32) -> bool {
        Cmp::operator_call_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const Rev), __base) as *const Cmp)),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Cmp> for Rev {
    unsafe fn upcast(__p: *mut Rev) -> *mut Cmp {
        (base_ptr!(__p, __base) as *mut Cmp)
    }
}
impl Downcast<Rev> for Cmp {
    unsafe fn downcast(__p: *mut Cmp) -> *mut Rev {
        (derived_ptr!(__p, Rev, __base) as *mut Rev)
    }
}
impl Polymorphic for Rev {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Rev) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Cmp);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Rev {
    unsafe fn delete_virtual(__p: *mut Rev) {
        let __p = (base_ptr!(__p, __base) as *mut Cmp);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Rev {
    unsafe fn destroy_virtual(this: LvalueRef<Rev>) {
        let __p = (this.as_ptr() as *mut Rev);
        let __p = (base_ptr!(__p, __base) as *mut Cmp);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Rev {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = (this.as_ptr() as *const Rev);
        return ((a) > (b));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Rev>>) {
        let _a0 = (_a0.as_ptr() as *const Rev);
        Cmp::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Rev>) {
        let _a0 = (_a0.as_ptr() as *mut Rev);
        Cmp::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Cmp::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
}
pub unsafe fn ask_17(c: LvalueRef<Const<Cmp>>, mut a: i32, mut b: i32) -> bool {
    let c = (c.as_ptr() as *const Cmp);
    return Cmp::operator_call_virtual(LvalueRef::bind(&raw const (*c)), a, b);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Acc {
    pub __vptr: VPtr<Acc_VTable>,
    bal: i32,
}
pub struct Acc_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Acc, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Acc),
    pub __destroy: unsafe fn(*mut Acc),
    pub fee: unsafe fn(LvalueRef<Const<Acc>>) -> i32,
    pub wd_3: unsafe fn(LvalueRef<Acc>, i32),
}
impl Acc {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Acc>(c"3Acc"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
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
        fee: |__this| unsafe { Acc::fee(LvalueRef::bind((__this.as_ptr() as *const Acc))) },
        wd_3: |__this, __a0| unsafe {
            Acc::wd_3(LvalueRef::bind((__this.as_ptr() as *mut Acc)), __a0)
        },
    };
    pub unsafe fn fee_virtual(this: LvalueRef<Const<Acc>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Acc)).__vptr.get().fee;
        __f(this)
    }
    pub unsafe fn wd_3_virtual(this: LvalueRef<Acc>, __a0: i32) {
        let __f = (*(this.as_ptr() as *mut Acc)).__vptr.get().wd_3;
        __f(this, __a0)
    }
}
impl Polymorphic for Acc {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Acc) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Acc);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Acc {
    unsafe fn delete_virtual(__p: *mut Acc) {
        let __p = (__p as *mut Acc);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Acc {
    unsafe fn destroy_virtual(this: LvalueRef<Acc>) {
        let __p = (this.as_ptr() as *mut Acc);
        let __p = (__p as *mut Acc);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Acc {
    unsafe fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Acc);
        return 1;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut b: i32) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Acc::__VTABLE_0));
        (&raw mut (*this).bal).write(b);
    }
    pub unsafe fn wd_3(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Acc);
        (*this).bal -= ((x) + (Acc::fee_virtual(LvalueRef::bind((this).cast_const()))));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Acc);
        return (*this).bal;
    }
    pub unsafe fn wd_5(this: LvalueRef<Self>, mut d: f64) {
        let this = (this.as_ptr() as *mut Acc);
        (*this).bal -= (d as i32);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Acc>>) {
        let _a0 = (_a0.as_ptr() as *const Acc);
        (&raw mut (*this).__vptr).write(VPtr::new(&Acc::__VTABLE_0));
        (&raw mut (*this).bal).write((*_a0).bal);
    }
}
impl Destructible for Acc {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Acc);
        (&raw mut (*this).__vptr).write(VPtr::new(&Acc::__VTABLE_0));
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
pub struct Sav {
    pub __base: Acc,
}
impl Sav {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Sav>(c"3Sav"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Sav, __base) as *mut Sav);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Sav>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
                return (base_ptr!(__p, __base) as *mut Acc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Sav, __base) as *mut Sav);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Sav, __base) as *mut Sav);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        fee: |__this| unsafe {
            Sav::fee(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Acc), Sav, __base) as *const Sav),
            ))
        },
        wd_3: |__this, __a0| unsafe {
            Sav::wd(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Acc), Sav, __base) as *mut Sav),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn fee_virtual(this: LvalueRef<Const<Sav>>) -> i32 {
        Acc::fee_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Sav), __base) as *const Acc),
        ))
    }
    pub unsafe fn wd_virtual(this: LvalueRef<Sav>, __a0: i32) {
        Acc::wd_3_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Sav), __base) as *mut Acc)),
            __a0,
        )
    }
}
impl Upcast<Acc> for Sav {
    unsafe fn upcast(__p: *mut Sav) -> *mut Acc {
        (base_ptr!(__p, __base) as *mut Acc)
    }
}
impl Downcast<Sav> for Acc {
    unsafe fn downcast(__p: *mut Acc) -> *mut Sav {
        (derived_ptr!(__p, Sav, __base) as *mut Sav)
    }
}
impl Polymorphic for Sav {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Sav) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Acc);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Sav {
    unsafe fn delete_virtual(__p: *mut Sav) {
        let __p = (base_ptr!(__p, __base) as *mut Acc);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Sav {
    unsafe fn destroy_virtual(this: LvalueRef<Sav>) {
        let __p = (this.as_ptr() as *mut Sav);
        let __p = (base_ptr!(__p, __base) as *mut Acc);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Sav {
    unsafe fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Sav);
        return 5;
    }
    pub unsafe fn wd(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Sav);
        if ((x) > (10)) {
            Acc::wd_3(LvalueRef::bind(&raw mut (*this).__base), x);
        } else {
            (*this).__base.bal -= 1;
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Sav>>) {
        let _a0 = (_a0.as_ptr() as *const Sav);
        Acc::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Sav>) {
        let _a0 = (_a0.as_ptr() as *mut Sav);
        Acc::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, mut __a0: i32) {
        Acc::constructor_1(&raw mut (*this).__base, __a0);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Log {
    pub __vptr: VPtr<Log_VTable>,
}
pub struct Log_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Log, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Log),
    pub __destroy: unsafe fn(*mut Log),
    pub id: unsafe fn(LvalueRef<Log>) -> i32,
}
impl Log {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log>(c"3Log"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Log>() {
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
        id: |__this| unsafe { Log::id(LvalueRef::bind((__this.as_ptr() as *mut Log))) },
    };
    pub unsafe fn id_virtual(this: LvalueRef<Log>) -> i32 {
        let __f = (*(this.as_ptr() as *mut Log)).__vptr.get().id;
        __f(this)
    }
}
impl Polymorphic for Log {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Log) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Log);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Log {
    unsafe fn delete_virtual(__p: *mut Log) {
        let __p = (__p as *mut Log);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Log {
    unsafe fn destroy_virtual(this: LvalueRef<Log>) {
        let __p = (this.as_ptr() as *mut Log);
        let __p = (__p as *mut Log);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Log {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*libcc2rs::LazyStatic::get(&raw mut cnt_18)).postfix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Log>>) {
        let _a0 = (_a0.as_ptr() as *const Log);
        (&raw mut (*this).__vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*libcc2rs::LazyStatic::get(&raw mut cnt_18)).postfix_inc();
    }
    pub unsafe fn id(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Log);
        return 1;
    }
}
impl Destructible for Log {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Log);
        (&raw mut (*this).__vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*libcc2rs::LazyStatic::get(&raw mut cnt_18)).postfix_dec();
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut cnt_18: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Log2 {
    pub __base: Log,
}
impl Log2 {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log2>(c"4Log2"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Log2, __base) as *mut Log2);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Log2>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Log>() {
                return (base_ptr!(__p, __base) as *mut Log).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Log2, __base) as *mut Log2);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Log2, __base) as *mut Log2);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| unsafe {
            Log2::id(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut Log), Log2, __base) as *mut Log2),
            ))
        },
    };
    pub unsafe fn id_virtual(this: LvalueRef<Log2>) -> i32 {
        Log::id_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut Log2), __base) as *mut Log),
        ))
    }
}
impl Upcast<Log> for Log2 {
    unsafe fn upcast(__p: *mut Log2) -> *mut Log {
        (base_ptr!(__p, __base) as *mut Log)
    }
}
impl Downcast<Log2> for Log {
    unsafe fn downcast(__p: *mut Log) -> *mut Log2 {
        (derived_ptr!(__p, Log2, __base) as *mut Log2)
    }
}
impl Polymorphic for Log2 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Log2) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Log);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Log2 {
    unsafe fn delete_virtual(__p: *mut Log2) {
        let __p = (base_ptr!(__p, __base) as *mut Log);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Log2 {
    unsafe fn destroy_virtual(this: LvalueRef<Log2>) {
        let __p = (this.as_ptr() as *mut Log2);
        let __p = (base_ptr!(__p, __base) as *mut Log);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Log2 {
    pub unsafe fn id(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Log2);
        return 2;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Log2>>) {
        let _a0 = (_a0.as_ptr() as *const Log2);
        Log::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Log2>) {
        let _a0 = (_a0.as_ptr() as *mut Log2);
        Log::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Log::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: *mut Node = (base_ptr!(
        {
            let __p: *mut Bin = Box::leak(Box::new(<Bin>::zero_init()));
            Bin::constructor_1(
                __p,
                ('+' as libc::c_char),
                (base_ptr!(
                    {
                        let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
                        Num::constructor_1(__p, 3);
                        __p
                    },
                    __base
                ) as *mut Node),
                (base_ptr!(
                    {
                        let __p: *mut Bin = Box::leak(Box::new(<Bin>::zero_init()));
                        Bin::constructor_1(
                            __p,
                            ('*' as libc::c_char),
                            (base_ptr!(
                                {
                                    let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
                                    Num::constructor_1(__p, 4);
                                    __p
                                },
                                __base
                            ) as *mut Node),
                            (base_ptr!(
                                {
                                    let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
                                    Num::constructor_1(__p, 5);
                                    __p
                                },
                                __base
                            ) as *mut Node),
                        );
                        __p
                    },
                    __base
                ) as *mut Node),
            );
            __p
        },
        __base
    ) as *mut Node);
    let mut c: *mut Node = Node::clone_virtual(LvalueRef::bind(&raw const (*(n).cast_const())));
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (Node::eval_virtual(LvalueRef::bind(&raw const (*(n).cast_const())))),
    );
    {
        let __p = n;
        if !__p.is_null() {
            let __p = (__p as *mut Node);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (Node::eval_virtual(LvalueRef::bind(&raw const (*(c).cast_const())))),
        ((*((Node::label_virtual(LvalueRef::bind(&raw const (*(c).cast_const())))).as_ptr()
            as *const Vec<libc::c_char>))
            .as_ptr()),
    );
    let mut b: *mut Bin = (derived_ptr!(c, Bin, __base) as *mut Bin);
    let mut b2: *mut Bin = Bin::clone_virtual(LvalueRef::bind(&raw const (*(b).cast_const())));
    libc::printf(
        c"%c %d %s\n".as_ptr() as *const libc::c_char,
        ((*b2).op as i32),
        (Node::eval_virtual(LvalueRef::bind(&raw const (*((*b2).l).cast_const())))),
        ((*((Node::label_virtual(LvalueRef::bind(&raw const (*((*b2).l).cast_const())))).as_ptr()
            as *const Vec<libc::c_char>))
            .as_ptr()),
    );
    {
        let __p = b2;
        if !__p.is_null() {
            let __p = (base_ptr!(__p, __base) as *mut Node);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    {
        let __p = c;
        if !__p.is_null() {
            let __p = (__p as *mut Node);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    let mut i: I1 = <I1>::default();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (CRTP_I1_::call(LvalueRef::bind(&raw mut i.__base))),
    );
    object!(d, Dbl::constructor_1());
    object!(k, Cat::constructor_1());
    {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %s\n".as_ptr() as *const libc::c_char,
            (Handler_int_::run(LvalueRef::bind(&raw mut d.__base), 3)),
            ((*temporary!(
                __tmp_8,
                ({
                    temporary!(
                        __tmp_9 = std::slice::from_raw_parts(
                            (c"a".as_ptr()),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    Handler_std_basic_string_char__::run(
                        LvalueRef::bind(&raw mut k.__base),
                        &raw mut __tmp_8,
                        ParameterObject::bind(&mut __tmp_9),
                    )
                })
            ))
            .as_ptr()),
        )
    };
    let h: *mut Handler_int_ = &mut d.__base;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Handler_int_::handle_virtual(LvalueRef::bind(&raw mut (*h)), 5)),
    );
    object!(r, Rev::constructor_1());
    object!(q, Cmp::constructor_1());
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (ask_17(LvalueRef::bind(&r.__base), 1, 2) as i32),
        (ask_17(LvalueRef::bind(&q), 1, 2) as i32),
    );
    object!(s, Sav::constructor_4(100));
    let mut a: *mut Acc = (&mut s.__base as *mut Acc);
    Acc::wd_3_virtual(LvalueRef::bind(&raw mut (*a)), 20);
    Acc::wd_3_virtual(LvalueRef::bind(&raw mut (*a)), 5);
    Acc::wd_5(LvalueRef::bind(&raw mut (*a)), 2.5_f64);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Acc::get(LvalueRef::bind(&raw const (*(a).cast_const())))),
    );
    {
        object!(l, Log2::constructor_1());
        object!(m, Log::constructor_2(LvalueRef::bind(&l.__base)));
        let mut p: *mut Log = (&mut l.__base as *mut Log);
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (*libcc2rs::LazyStatic::get(&raw mut cnt_18)),
            (Log::id_virtual(LvalueRef::bind(&raw mut (*p)))),
            (Log::id(LvalueRef::bind(&raw mut m))),
        );
        let mut arr: [Log2; 3] = ZeroInitialization::zero_init();
        for __tmp_10 in 0..3 {
            Log2::constructor_1(&raw mut (*&raw mut arr)[__tmp_10]);
        }
        let _dtor_arr = DestroyGuard::new(&raw mut arr);
        let z: *mut Log = &mut arr[(1) as usize].__base;
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*libcc2rs::LazyStatic::get(&raw mut cnt_18)),
            (Log::id_virtual(LvalueRef::bind(&raw mut (*z)))),
        );
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut cnt_18)),
    );
    object!(mm, std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___::constructor_1());
    {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_11 = 1 ); std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ :: operator_index_4 ( LvalueRef::bind(&raw mut mm ) , RvalueRef ::bind ( & mut __tmp_11 ) , ) } ) ).as_ptr() as *mut *mut Node ) ) = (base_ptr!({ let __p: *mut Num  = Box::leak(Box::new(<Num >::zero_init())); Num::constructor_1(__p, 9 ) ;
__p } , __base) as *mut Node )
    };
    {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( Node::eval_virtual ( LvalueRef::bind(&raw const ( * ( ( * ((( { temporary!(__tmp_12 = 1 ); std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ :: operator_index_4 ( LvalueRef::bind(&raw mut mm ) , RvalueRef ::bind ( & mut __tmp_12 ) , ) } ) ).as_ptr() as *mut *mut Node ) ) ) .cast_const() ) ) , ) ) , )
    };
    {
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        {
            let __p = ( * ((( { temporary!(__tmp_13 = 1 ); std_map_int__Node_ptr__std_less_int___std_allocator_std_pair_const_int__Node_ptr___ :: operator_index_4 ( LvalueRef::bind(&raw mut mm ) , RvalueRef ::bind ( & mut __tmp_13 ) , ) } ) ).as_ptr() as *mut *mut Node ) ) ;
            if !__p.is_null() {
                let __p = (__p as *mut Node);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        }
    };
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    type IndirectionResult = LvalueRef<(i32, *mut Node)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, *mut Node)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, *mut Node))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Node_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut cnt_18);
}
