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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, Tracked);
    type Pointer = *mut (i32, Tracked);
    type Reference = LvalueRef<(i32, Tracked)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, Tracked);
    type Pointer = *const (i32, Tracked);
    type Reference = LvalueRef<Const<(i32, Tracked)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Tracked__::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
    args: LvalueRef<Const<(i32, Tracked)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    let args = args.as_ptr() as *const (i32, Tracked);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Tracked__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
    args: RvalueRef<(i32, Tracked)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    let args = args.as_ptr() as *mut (i32, Tracked);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Tracked__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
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
    __return: *mut CxxAllocator<(i32, Tracked)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(i32, Tracked)>>,
    other: LvalueRef<CxxAllocator<(i32, Tracked)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, Tracked)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, Tracked)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(i32, Tracked)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Tracked)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, Tracked)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, Tracked)>;
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_9(
    a: LvalueRef<CxxAllocator<(i32, Tracked)>>,
    b: LvalueRef<CxxAllocator<(i32, Tracked)>>,
) {
    let a = a.as_ptr() as *mut CxxAllocator<(i32, Tracked)>;
    let b = b.as_ptr() as *mut CxxAllocator<(i32, Tracked)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__Tracked_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__Tracked_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Tracked)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, Tracked);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__,
    pub __allocator_: *mut CxxAllocator<(i32, Tracked)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, Tracked)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, Tracked)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Tracked____std_pair_const_int__Tracked___std_allocator_std_pair_const_int__Tracked___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, Tracked)>>) {
        let args = args.as_ptr() as *const (i32, Tracked);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, Tracked)>) {
        let args = args.as_ptr() as *mut (i32, Tracked);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(<Tracked>::default());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Tracked),
}
impl std___cpp2rust_tree_node_std_pair_const_int__Tracked__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_int__Tracked__;
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            &raw mut (*this).value,
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__Tracked__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__;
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Tracked)> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Tracked__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Tracked) {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Tracked__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__))
            .value as *mut (i32, Tracked);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_;
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, Tracked);
    type Pointer = *mut (i32, Tracked);
    type Reference = LvalueRef<(i32, Tracked)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>>,
    ) {
        let other = other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, Tracked);
    type Pointer = *const (i32, Tracked);
    type Reference = LvalueRef<Const<(i32, Tracked)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, Tracked)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . compare_ ).bind_lvalue(), (& mut ( * other ) . compare_ ).bind_lvalue()) ;
  { let _a: *mut CxxAllocator<(i32, Tracked)>  = & mut ( * this ) . allocator_ ; let _b: *mut CxxAllocator<(i32, Tracked)>  = & mut ( * other ) . allocator_ ; __cpp2rust_swap_allocators_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; if   { let _a: *const CxxAllocator<(i32, Tracked)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Tracked)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__  = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__new_77_struct_std_pair_const_int__struct_Tracked_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Tracked) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Tracked__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Tracked__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__Tracked_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Tracked__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__new_77_const_struct_std_pair_const_int__struct_Tracked__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Tracked__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Tracked__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_int__struct_Tracked__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Tracked) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let args =  args.as_ptr() as *const (i32, Tracked)  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__struct_Tracked_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Tracked) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let args =  args.as_ptr() as *mut (i32, Tracked)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, Tracked)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Tracked)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, Tracked)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Tracked)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, Tracked)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Tracked)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__Tracked__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Tracked__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_ , }
impl std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  ;
        let other =  other.as_ptr() as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  ;
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::swap ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( & mut ( * other ) . __base ) , ) ;
    }
    pub unsafe fn operator_index_5(
        this: LvalueRef<Self>,
        key: RvalueRef<i32>,
    ) -> LvalueRef<Tracked> {
        let this =  this.as_ptr() as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  ;
        let key = key.as_ptr() as *mut i32;
        return LvalueRef::bind({
            temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_, bool) = ZeroInitialization::zero_init());
            & mut (  * std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_3, std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___,
            >,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  ;
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  ;
        std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_11(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this =  this.as_ptr() as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  ;
        let key = key.as_ptr() as *mut i32;
        std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::__try_emplace_18_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_18_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this =  this.as_ptr() as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  ;
        let key = key.as_ptr() as *mut i32;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Tracked__  =   { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
        return;
    }
}
pub unsafe fn swap_17(
    a: LvalueRef<std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___>,
    b: LvalueRef<std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___>,
) {
    let a = a.as_ptr()
        as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___;
    let b = b.as_ptr()
        as *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___;
    std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_18(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub static mut copies_19: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Tracked {
    pub v: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_ptr() as *const Tracked;
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<Tracked>) {
        let o = o.as_ptr() as *mut Tracked;
        (&raw mut (*this).v).write((*o).v);
    }
}
impl CopyAssignable for Tracked {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Tracked>>,
    ) -> LvalueRef<Tracked> {
        let this = this.as_ptr() as *mut Tracked;
        let o = o.as_ptr() as *const Tracked;
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Tracked {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = this.as_ptr() as *mut Tracked;
        let o = o.as_ptr() as *mut Tracked;
        (*this).v = (*o).v;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Pair {
    pub x: Tracked,
    pub y: Tracked,
}
impl Pair {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Pair>>) {
        let _a0 = _a0.as_ptr() as *const Pair;
        Tracked::constructor_3(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        Tracked::constructor_3(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Pair>) {
        let _a0 = _a0.as_ptr() as *mut Pair;
        Tracked::constructor_4(&raw mut (*this).x, RvalueRef::bind(&mut (*_a0).x));
        Tracked::constructor_4(&raw mut (*this).y, RvalueRef::bind(&mut (*_a0).y));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Pair {
    fn default() -> Self {
        unsafe {
            Pair {
                x: <Tracked>::default(),
                y: <Tracked>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Arrays {
    pub a: [Tracked; 2],
    pub b: [Tracked; 2],
}
impl Arrays {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Arrays>>) {
        let _a0 = _a0.as_ptr() as *const Arrays;
        for __tmp_5 in 0..2 {
            Tracked::constructor_3(
                &raw mut (*&raw mut (*this).a)[__tmp_5],
                LvalueRef::bind((*_a0).a.as_ptr().offset((__tmp_5) as isize) as *const Tracked),
            );
        }
        for __tmp_6 in 0..2 {
            Tracked::constructor_3(
                &raw mut (*&raw mut (*this).b)[__tmp_6],
                LvalueRef::bind((*_a0).b.as_ptr().offset((__tmp_6) as isize) as *const Tracked),
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Arrays>) {
        let _a0 = _a0.as_ptr() as *mut Arrays;
        for __tmp_7 in 0..2 {
            Tracked::constructor_4(
                &raw mut (*&raw mut (*this).a)[__tmp_7],
                RvalueRef::bind(&mut (*_a0).a[__tmp_7]),
            );
        }
        for __tmp_8 in 0..2 {
            Tracked::constructor_4(
                &raw mut (*&raw mut (*this).b)[__tmp_8],
                RvalueRef::bind(&mut (*_a0).b[__tmp_8]),
            );
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arrays {
    fn default() -> Self {
        unsafe {
            Arrays {
                a: std::array::from_fn::<_, 2, _>(|_| <Tracked>::default()),
                b: std::array::from_fn::<_, 2, _>(|_| <Tracked>::default()),
            }
        }
    }
}
pub static mut copy_only_copies_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copy_only_dtors_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct CopyOnly {
    pub v: i32,
}
impl CopyOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<CopyOnly>>) {
        let o = o.as_ptr() as *const CopyOnly;
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_20)).prefix_inc();
    }
}
impl Destructible for CopyOnly {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut CopyOnly;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_21)).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<CopyOnly>>,
    ) -> LvalueRef<CopyOnly> {
        let this = this.as_ptr() as *mut CopyOnly;
        let o = o.as_ptr() as *const CopyOnly;
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_20)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct CopyOnlyPair {
    pub x: CopyOnly,
    pub y: CopyOnly,
}
impl CopyOnlyPair {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<CopyOnlyPair>>) {
        let _a0 = _a0.as_ptr() as *const CopyOnlyPair;
        CopyOnly::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        CopyOnly::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<CopyOnlyPair>) {
        let _a0 = _a0.as_ptr() as *mut CopyOnlyPair;
        CopyOnly::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        CopyOnly::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
}
pub static mut moves_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut move_assigns_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moved_dtors_24: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Moved {
    pub v: i32,
}
impl Moved {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Moved>>) {
        let o = o.as_ptr() as *const Moved;
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Moved>) {
        let o = o.as_ptr() as *mut Moved;
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_22)).prefix_inc();
    }
}
impl CopyAssignable for Moved {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Moved>>) -> LvalueRef<Moved> {
        let this = this.as_ptr() as *mut Moved;
        let o = o.as_ptr() as *const Moved;
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for Moved {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Moved>) -> LvalueRef<Moved> {
        let this = this.as_ptr() as *mut Moved;
        let o = o.as_ptr() as *mut Moved;
        (*this).v = (*o).v;
        (*o).v = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_23)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Moved {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Moved;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_24)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct MovedPair {
    pub x: Moved,
    pub y: Moved,
}
impl MovedPair {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<MovedPair>>) {
        let _a0 = _a0.as_ptr() as *const MovedPair;
        Moved::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        Moved::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<MovedPair>) {
        let _a0 = _a0.as_ptr() as *mut MovedPair;
        Moved::constructor_3(&raw mut (*this).x, RvalueRef::bind(&mut (*_a0).x));
        Moved::constructor_3(&raw mut (*this).y, RvalueRef::bind(&mut (*_a0).y));
    }
}
pub unsafe fn swapped_once_25() -> bool {
    let mut ok: bool = ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_22)) == (1))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_23)) == (2))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_24)) == (1));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_22)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_23)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_24)) = 0;
            *std::cell::LazyCell::force_mut(&mut *&raw mut moved_dtors_24)
        };
        *std::cell::LazyCell::force_mut(&mut *&raw mut move_assigns_23)
    };
    return ok;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub p: std_unique_ptr_int__std_default_delete_int__,
}
impl Owner {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_ptr() as *mut Owner;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).p,
            RvalueRef::bind(&mut (*_a0).p),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_int__std_default_delete_int__::construct_1(&raw mut (*this).p);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Tracked::constructor_2(1));
    object!(b, Tracked::constructor_2(2));
    swap((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
    assert!(((a.v) == (2)) && ((b.v) == (1)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    object!(m1, std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::constructor_1());
    {
        temporary!(__tmp_9: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_9, Tracked::constructor_2(&raw mut __tmp_9, 10));
            assign!(( * ((  { temporary!(__tmp_10 = 1 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m1 ) , RvalueRef ::bind ( & mut __tmp_10 ) , ) }   ).as_ptr() as *mut Tracked ) )  = RvalueRef(__tmp_9))
        }
    };
    {
        temporary!(__tmp_11: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_11, Tracked::constructor_2(&raw mut __tmp_11, 20));
            assign!(( * ((  { temporary!(__tmp_12 = 2 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m1 ) , RvalueRef ::bind ( & mut __tmp_12 ) , ) }   ).as_ptr() as *mut Tracked ) )  = RvalueRef(__tmp_11))
        }
    };
    object!(m2, std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::constructor_1());
    {
        temporary!(__tmp_13: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_13, Tracked::constructor_2(&raw mut __tmp_13, 30));
            assign!(( * ((  { temporary!(__tmp_14 = 3 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m2 ) , RvalueRef ::bind ( & mut __tmp_14 ) , ) }   ).as_ptr() as *mut Tracked ) )  = RvalueRef(__tmp_13))
        }
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        swap(( (  { temporary!(__tmp_15 = 1 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m1 ) , RvalueRef ::bind ( & mut __tmp_15 ) , ) }   ).as_ptr() as *mut Tracked   ).bind_lvalue(), ( (  { temporary!(__tmp_16 = 2 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m1 ) , RvalueRef ::bind ( & mut __tmp_16 ) , ) }   ).as_ptr() as *mut Tracked   ).bind_lvalue())
    };
    {
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        assert!( (   ( ( * ((  { temporary!(__tmp_17 = 1 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m1 ) , RvalueRef ::bind ( & mut __tmp_17 ) , ) }   ).as_ptr() as *mut Tracked ) ) . v ) == ( 20 )   ) && (   ( ( * ((  { temporary!(__tmp_18 = 2 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m1 ) , RvalueRef ::bind ( & mut __tmp_18 ) , ) }   ).as_ptr() as *mut Tracked ) ) . v ) == ( 10 )   )  )
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    swap_17(LvalueRef::bind(&mut m1), LvalueRef::bind(&mut m2));
    {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        assert!( (   ( std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(&raw const m1 . __base ) , ) ) == ( 1_usize )   ) && (   ( ( * ((  { temporary!(__tmp_19 = 3 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m1 ) , RvalueRef ::bind ( & mut __tmp_19 ) , ) }   ).as_ptr() as *mut Tracked ) ) . v ) == ( 30 )   )  )
    };
    {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        assert!( (   ( std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(&raw const m2 . __base ) , ) ) == ( 2_usize )   ) && (   ( ( * ((  { temporary!(__tmp_20 = 1 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m2 ) , RvalueRef ::bind ( & mut __tmp_20 ) , ) }   ).as_ptr() as *mut Tracked ) ) . v ) == ( 20 )   ) && (   ( ( * ((  { temporary!(__tmp_21 = 2 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut m2 ) , RvalueRef ::bind ( & mut __tmp_21 ) , ) }   ).as_ptr() as *mut Tracked ) ) . v ) == ( 10 )   )  )
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    let mut arr: [Tracked; 3] = ZeroInitialization::zero_init();
    {
        Tracked::constructor_2(&raw mut (*&raw mut arr)[0], 1);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[1], 2);
        Tracked::constructor_2(&raw mut (*&raw mut arr)[2], 3);
    };
    swap(
        (&mut arr[(0) as usize]).bind_lvalue(),
        (&mut arr[(2) as usize]).bind_lvalue(),
    );
    assert!(((arr[(0) as usize].v) == (3)) && ((arr[(2) as usize].v) == (1)));
    swap(
        (&mut arr[(1) as usize]).bind_lvalue(),
        (&mut arr[(1) as usize]).bind_lvalue(),
    );
    assert!((arr[(1) as usize].v) == (2));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    object!(vec_, CxxVector<Tracked>, |vec_| Constructor::construct(
        vec_,
        ()
    ));
    &mut *CxxVector::emplace_back(
        (&mut vec_).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (4)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut vec_).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (5)),),
    );
    swap(
        (&mut *(vec_).element(0_usize)).bind_lvalue(),
        (&mut *(vec_).element(1_usize)).bind_lvalue(),
    );
    assert!((((*(vec_).element(0_usize)).v) == (5)) && (((*(vec_).element(1_usize)).v) == (4)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    let mut pairs: [Pair; 2] = ZeroInitialization::zero_init();
    {
        {
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[0]).x, 6);
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[0]).y, 7);
        };
        {
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[1]).x, 8);
            Tracked::constructor_2(&raw mut (*&raw mut (*&raw mut pairs)[1]).y, 9);
        };
    };
    object!(p, Pair, |p| {
        Tracked::constructor_2(&raw mut (*p).x, 10);
        Tracked::constructor_2(&raw mut (*p).y, 11);
    });
    swap(
        (&mut pairs[(0) as usize].x).bind_lvalue(),
        (&mut p.y).bind_lvalue(),
    );
    assert!(((pairs[(0) as usize].x.v) == (11)) && ((p.y.v) == (6)));
    swap(
        (&mut pairs[(0) as usize]).bind_lvalue(),
        (&mut pairs[(1) as usize]).bind_lvalue(),
    );
    assert!(((pairs[(0) as usize].x.v) == (8)) && ((pairs[(1) as usize].x.v) == (11)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    swap((&mut p.x).bind_lvalue(), (&mut p.y).bind_lvalue());
    assert!(((p.x.v) == (6)) && ((p.y.v) == (10)));
    swap(
        (&mut pairs[(0) as usize].x).bind_lvalue(),
        (&mut pairs[(1) as usize].y).bind_lvalue(),
    );
    assert!(((pairs[(0) as usize].x.v) == (7)) && ((pairs[(1) as usize].y.v) == (8)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    let mut arrays: Arrays = <Arrays>::default();
    arrays.a[(0) as usize].v = 1;
    arrays.b[(1) as usize].v = 2;
    swap(
        (&mut arrays.a[(0) as usize]).bind_lvalue(),
        (&mut arrays.b[(1) as usize]).bind_lvalue(),
    );
    assert!(((arrays.a[(0) as usize].v) == (2)) && ((arrays.b[(1) as usize].v) == (1)));
    swap(
        (&mut arrays.a[(0) as usize]).bind_lvalue(),
        (&mut arrays.a[(1) as usize]).bind_lvalue(),
    );
    assert!(((arrays.a[(0) as usize].v) == (0)) && ((arrays.a[(1) as usize].v) == (2)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    object!(grid, CxxVector<CxxVector<Tracked>>, |grid| {
        Constructor::construct(grid, (2_usize,))
    });
    &mut *CxxVector::emplace_back(
        (&mut *(grid).element(0_usize)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (1)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut *(grid).element(0_usize)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (2)),),
    );
    &mut *CxxVector::emplace_back(
        (&mut *(grid).element(1_usize)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (3)),),
    );
    swap(
        (&mut *(*(grid).element(0_usize)).element(1_usize)).bind_lvalue(),
        (&mut *(*(grid).element(1_usize)).element(0_usize)).bind_lvalue(),
    );
    assert!(
        (((*(*(grid).element(0_usize)).element(1_usize)).v) == (3))
            && (((*(*(grid).element(1_usize)).element(0_usize)).v) == (2))
    );
    swap(
        (&mut *(grid).element(0_usize)).bind_lvalue(),
        (&mut *(grid).element(1_usize)).bind_lvalue(),
    );
    assert!(
        (((*(grid).element(0_usize)).size()) == (1_usize))
            && (((*(*(grid).element(0_usize)).element(0_usize)).v) == (2))
    );
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    let mut maps: [ std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ ; 2]  = ZeroInitialization::zero_init();
    for __tmp_22 in 0..2 {
        std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___::constructor_1(&raw mut (*&raw mut maps)[__tmp_22]) ;
    }
    let _dtor_maps = DestroyGuard::new(&raw mut maps);
    {
        temporary!(__tmp_23: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_23, Tracked::constructor_2(&raw mut __tmp_23, 1));
            assign!(( * ((  { temporary!(__tmp_24 = 1 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut maps [ ( 0 ) as usize ] ) , RvalueRef ::bind ( & mut __tmp_24 ) , ) }   ).as_ptr() as *mut Tracked ) )  = RvalueRef(__tmp_23))
        }
    };
    {
        temporary!(__tmp_25: Tracked = ZeroInitialization::zero_init());
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_25, Tracked::constructor_2(&raw mut __tmp_25, 2));
            assign!(( * ((  { temporary!(__tmp_26 = 2 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut maps [ ( 1 ) as usize ] ) , RvalueRef ::bind ( & mut __tmp_26 ) , ) }   ).as_ptr() as *mut Tracked ) )  = RvalueRef(__tmp_25))
        }
    };
    {
        let _a: *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  = & mut maps [ ( 0 ) as usize ] ;
        let _b: *mut std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___  = & mut maps [ ( 1 ) as usize ] ;
        swap_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
    {
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        assert!( (   ( std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(&raw const maps [ ( 0 ) as usize ] . __base ) , ) ) == ( 1_usize )   ) && (   ( ( * ((  { temporary!(__tmp_27 = 2 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut maps [ ( 0 ) as usize ] ) , RvalueRef ::bind ( & mut __tmp_27 ) , ) }   ).as_ptr() as *mut Tracked ) ) . v ) == ( 2 )   )  )
    };
    {
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        assert!( (   ( std___cpp2rust_tree_int__std_pair_const_int__Tracked___std___cpp2rust_key_of_map_int__Tracked___std_less_int___std_allocator_std_pair_const_int__Tracked____true_::size ( LvalueRef::bind(&raw const maps [ ( 1 ) as usize ] . __base ) , ) ) == ( 1_usize )   ) && (   ( ( * ((  { temporary!(__tmp_28 = 1 ); std_map_int__Tracked__std_less_int___std_allocator_std_pair_const_int__Tracked___ :: operator_index_5 ( LvalueRef::bind(&raw mut maps [ ( 1 ) as usize ] ) , RvalueRef ::bind ( & mut __tmp_28 ) , ) }   ).as_ptr() as *mut Tracked ) ) . v ) == ( 1 )   )  )
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    swap((&mut c1).bind_lvalue(), (&mut c2).bind_lvalue());
    assert!(((c1.v) == (2)) && ((c2.v) == (1)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_20)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_21)) == (1))
    );
    object!(cp, CopyOnlyPair, |cp| {
        CopyOnly::constructor_1(&raw mut (*cp).x, 3);
        CopyOnly::constructor_1(&raw mut (*cp).y, 4);
    });
    swap((&mut cp.x).bind_lvalue(), (&mut cp.y).bind_lvalue());
    assert!(((cp.x.v) == (4)) && ((cp.y.v) == (3)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_20)) == (6))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_21)) == (2))
    );
    let mut carr: [CopyOnly; 2] = ZeroInitialization::zero_init();
    {
        CopyOnly::constructor_1(&raw mut (*&raw mut carr)[0], 5);
        CopyOnly::constructor_1(&raw mut (*&raw mut carr)[1], 6);
    };
    let _dtor_carr = DestroyGuard::new(&raw mut carr);
    swap(
        (&mut carr[(0) as usize]).bind_lvalue(),
        (&mut carr[(1) as usize]).bind_lvalue(),
    );
    assert!(((carr[(0) as usize].v) == (6)) && ((carr[(1) as usize].v) == (5)));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_copies_20)) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copy_only_dtors_21)) == (3))
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    swap((&mut mv1).bind_lvalue(), (&mut mv2).bind_lvalue());
    assert!(((mv1.v) == (2)) && ((mv2.v) == (1)));
    assert!(swapped_once_25());
    object!(mp, MovedPair, |mp| {
        Moved::constructor_1(&raw mut (*mp).x, 3);
        Moved::constructor_1(&raw mut (*mp).y, 4);
    });
    swap((&mut mp.x).bind_lvalue(), (&mut mp.y).bind_lvalue());
    assert!(((mp.x.v) == (4)) && ((mp.y.v) == (3)));
    assert!(swapped_once_25());
    let mut marr: [Moved; 2] = ZeroInitialization::zero_init();
    {
        Moved::constructor_1(&raw mut (*&raw mut marr)[0], 5);
        Moved::constructor_1(&raw mut (*&raw mut marr)[1], 6);
    };
    let _dtor_marr = DestroyGuard::new(&raw mut marr);
    swap(
        (&mut marr[(0) as usize]).bind_lvalue(),
        (&mut marr[(1) as usize]).bind_lvalue(),
    );
    assert!(((marr[(0) as usize].v) == (6)) && ((marr[(1) as usize].v) == (5)));
    assert!(swapped_once_25());
    swap((&mut mv1).bind_lvalue(), (&mut mv1).bind_lvalue());
    assert!((mv1.v) == (2));
    assert!(swapped_once_25());
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_19)) == (0));
    object!(o1, Owner, |o1| {
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_29 = 1);
                make_unique_18(&raw mut (*o1).p, RvalueRef::bind(&mut __tmp_29))
            };
        }
    });
    object!(o2, Owner, |o2| {
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_30 = 2);
                make_unique_18(&raw mut (*o2).p, RvalueRef::bind(&mut __tmp_30))
            };
        }
    });
    swap((&mut o1).bind_lvalue(), (&mut o2).bind_lvalue());
    assert!(
        ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const o1.p
        ),))
        .as_ptr() as *mut i32))
            == (2))
            && ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                &raw const o2.p
            ),))
            .as_ptr() as *mut i32))
                == (1))
    );
    return *std::cell::LazyCell::force_mut(&mut *&raw mut copies_19);
}
pub unsafe fn allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<Tracked>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Tracked {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Tracked>;
    return <CxxAllocator<Tracked> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<CxxVector<Tracked>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<Tracked> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<Tracked>>;
    return <CxxAllocator<CxxVector<Tracked>> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_28(_a0: LvalueRef<Const<CxxAllocator<Tracked>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Tracked>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Tracked>() as u64) as usize;
}
pub unsafe fn allocator_max_size_29(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<Tracked>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<Tracked>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<Tracked>>() as u64) as usize;
}
pub unsafe fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<Tracked>>,
    mut object: *mut Tracked,
    args: RvalueRef<Tracked>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Tracked>;
    let args = args.as_ptr() as *mut Tracked;
    {
        let __p: *mut Tracked = (object as *mut ::libc::c_void).cast();
        Tracked::constructor_4(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<CxxVector<Tracked>>>,
    mut object: *mut CxxVector<Tracked>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<Tracked>>;
    {
        let __p: *mut CxxVector<Tracked> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ());
        __p
    };
}
pub unsafe fn allocator_destroy_32(
    _a0: LvalueRef<CxxAllocator<Tracked>>,
    mut object: *mut Tracked,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Tracked>;
}
pub unsafe fn allocator_destroy_33(
    _a0: LvalueRef<CxxAllocator<CxxVector<Tracked>>>,
    mut object: *mut CxxVector<Tracked>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<Tracked>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Tracked
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Tracked::constructor_2(__p, *args);
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    type IndirectionResult = LvalueRef<(i32, Tracked)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Tracked)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Tracked))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Tracked {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Tracked::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Tracked::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Pair::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for CopyOnly {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        CopyOnly::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Moved {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Moved::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Owner {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Owner::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Tracked___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_19);
    std::cell::LazyCell::force(&*&raw const copy_only_copies_20);
    std::cell::LazyCell::force(&*&raw const copy_only_dtors_21);
    std::cell::LazyCell::force(&*&raw const moves_22);
    std::cell::LazyCell::force(&*&raw const move_assigns_23);
    std::cell::LazyCell::force(&*&raw const moved_dtors_24);
}
