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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true__
{
    type DifferenceType = i64;
    type ValueType = (i32, u64);
    type Pointer = *const (i32, u64);
    type Reference = LvalueRef<Const<(i32, u64)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
    args: RvalueRef<(i32, u64)>,
) -> *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, u64)>;
    let args = args.as_ptr() as *mut (i32, u64);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_int__unsigned_long__::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
    args: LvalueRef<Const<(i32, u64)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, u64)>;
    let args = args.as_ptr() as *const (i32, u64);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_int__unsigned_long__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_int__unsigned_long__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, u64)>;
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
    __return: *mut CxxAllocator<(i32, u64)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, u64)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, u64)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, u64)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, u64)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, u64)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(i32, u64)>>,
    other: LvalueRef<CxxAllocator<(i32, u64)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, u64)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, u64)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(i32, u64)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, u64)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, u64)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, u64)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_pair_int__unsigned_long__ {
    __empty: EmptyObject,
}
impl std_less_std_pair_int__unsigned_long__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, u64)>>,
        b: LvalueRef<Const<(i32, u64)>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_pair_int__unsigned_long__;
        let a = a.as_ptr() as *const (i32, u64);
        let b = b.as_ptr() as *const (i32, u64);
        return LessThanComparable::is_less((a).bind_lvalue_const(), (b).bind_lvalue_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_pair_int__unsigned_long__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_pair_int__unsigned_long__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, u64)>>) -> LvalueRef<Const<(i32, u64)>> {
        let value = value.as_ptr() as *const (i32, u64);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__,
    pub __allocator_: *mut CxxAllocator<(i32, u64)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, u64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, u64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__  = ( * this ) . __node_ ; __cpp2rust_delete_3 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { pub position : std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long____ { position : <std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int__unsigned_long____std_pair_int__unsigned_long___std_allocator_std_pair_int__unsigned_long___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(i32, u64)>) {
        let args = args.as_ptr() as *mut (i32, u64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, u64)>>) {
        let args = args.as_ptr() as *const (i32, u64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, u64),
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
    'loop_: while (link) == ((*parent).left) {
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
                __cpp2rust_tree_rotate_left_12(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_13(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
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
pub struct std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, u64)>> {
        let this = this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_int__unsigned_long__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_9((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, u64);
    type Pointer = *const (i32, u64);
    type Reference = LvalueRef<Const<(i32, u64)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_pair_int__unsigned_long__,
    allocator_: CxxAllocator<(i32, u64)>,
}
impl std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_pair_int__unsigned_long__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_4 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_, bool) , value: RvalueRef<(i32, u64) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let value =  value.as_ptr() as *mut (i32, u64)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const (i32, u64)   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const (i32, u64)   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__  = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__new_77_struct_std_pair_int__unsigned_long_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<(i32, u64) >>, ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let key =  key.as_ptr() as *const (i32, u64)  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__lower_bound_81_struct_std_pair_int__unsigned_long_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; __cpp2rust_delete_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; if   { let _a: *const CxxAllocator<(i32, u64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, u64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   ) } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_  = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__  = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__new_77_struct_std_pair_int__unsigned_long_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const (i32, u64) ) )  as *mut (i32, u64)) ) ) , ) ; std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<(i32, u64) >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int__unsigned_long__, __base) as *const std___cpp2rust_tree_node_std_pair_int__unsigned_long__ ) ) . value ) , ) ).as_ptr() as *const (i32, u64)   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, u64) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let key =  key.as_ptr() as *const (i32, u64)  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, u64)   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_10 ( parent , ) ;
} return if std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const (i32, u64)   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, u64)   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const (i32, u64)   ) , ) ) ;
;
;
__cpp2rust_tree_insert_14 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, u64)   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_pair_int__unsigned_long__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, u64)   ) , ) ;
;
;
std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ , ) -> std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; { return { temporary!(__tmp_1: (std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_1, std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_1 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int__unsigned_long__, __base) as *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__new_77_const_struct_std_pair_int__unsigned_long__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_int__unsigned_long__, __base) as *const std___cpp2rust_tree_node_std_pair_int__unsigned_long__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std_pair_int__unsigned_long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, u64) >, ) -> *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let args =  args.as_ptr() as *mut (i32, u64)  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_int__unsigned_long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, u64) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_int__unsigned_long__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let args =  args.as_ptr() as *const (i32, u64)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_std_pair_int__unsigned_long_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, u64) >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let key =  key.as_ptr() as *const (i32, u64)  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_pair_int__unsigned_long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, u64)   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, u64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, u64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, u64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, u64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, u64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, u64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ { pub __base : std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_ , }
impl std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___  ; std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___  ; std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct List_int__Node {
    pub key: i32,
    next_: *mut List_int__Node,
}
impl List_int__Node {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct List_int_ {
    head_: *mut List_int__Node,
}
impl List_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for List_int_ {
    fn default() -> Self {
        unsafe {
            List_int_ {
                head_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Table {
    pub list: List_int_,
}
impl Table {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Table {
    fn default() -> Self {
        unsafe {
            Table {
                list: <List_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Edit { pub gone : std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___ , pub moved : CxxVector<(i32, u64)> , }
impl Edit {
    pub unsafe fn remove(this: LvalueRef<Self>, mut level: i32, mut file: u64) {
        let this = this.as_ptr() as *mut Edit;
        {
            temporary!(__tmp_2: (i32, u64) = ZeroInitialization::zero_init());
            {
                let mut __v: (
                    std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_,
                    bool,
                ) = ZeroInitialization::zero_init();
                {
                    let __object = &raw mut (*this).gone.__base;
                    temporary!(
                        __tmp_2,
                        make_pair_16(
                            &raw mut __tmp_2,
                            LvalueRef::bind(&mut level),
                            LvalueRef::bind(&mut file),
                        )
                    );
                    std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::insert_38 ( LvalueRef::bind(__object) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_2 ) , )
                };
            }
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Edit>>) {
        let _a0 = _a0.as_ptr() as *const Edit;
        std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___::constructor_3(&raw mut (*this).gone, LvalueRef::bind(& ( * _a0 ) . gone )) ;
        Constructor::construct(
            &raw mut (*this).moved,
            ((&(*_a0).moved).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Edit>) {
        let _a0 = _a0.as_ptr() as *mut Edit;
        std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___::constructor_4(&raw mut (*this).gone, RvalueRef::bind(& mut ( * _a0 ) . gone )) ;
        Constructor::construct(&raw mut (*this).moved, ((&mut (*_a0).moved).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_set_std_pair_int__unsigned_long___std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long___::constructor_1(&raw mut (*this).gone) ;
        Constructor::construct(&raw mut (*this).moved, ());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: Table = <Table>::default();
    Table::add(LvalueRef::bind(&raw mut t), 3);
    Table::add(LvalueRef::bind(&raw mut t), 4);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Table::sum(LvalueRef::bind(&raw mut t)),
    );
    object!(e, Edit::constructor_1());
    Edit::remove(LvalueRef::bind(&raw mut e), 1, 2_u64);
    Edit::remove(LvalueRef::bind(&raw mut e), 1, 2_u64);
    Edit::move_(LvalueRef::bind(&raw mut e), 4, 5_u64);
    libc:: printf ( c"%zu %d\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::size ( LvalueRef::bind(&raw const e . gone . __base ) , )   ,   ( *(e . moved ).element( 0_usize  )  ).0   , ) ;
    Edit::clear(LvalueRef::bind(&raw mut e));
    libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::size ( LvalueRef::bind(&raw const e . gone . __base ) , )   , ) ;
    0
}
pub unsafe fn make_pair_16(__return: *mut (i32, u64), x: LvalueRef<i32>, y: LvalueRef<u64>) {
    let x = x.as_ptr() as *mut i32;
    let y = y.as_ptr() as *mut u64;
    {
        __return.write((*x, *y));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, u64)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, u64)>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, u64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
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
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {}
impl std___cpp2rust_tree_node_std_pair_int__unsigned_long__ {}
impl List_int__Node {
    pub unsafe fn constructor_1(this: *mut Self, k: LvalueRef<Const<i32>>) {
        let k = k.as_ptr() as *const i32;
        (&raw mut (*this).key).write(*k);
        (&raw mut (*this).next_).write(std::ptr::null_mut());
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> *mut List_int__Node {
        let this = this.as_ptr() as *mut List_int__Node;
        return (*this).next_;
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut n: *mut List_int__Node) {
        let this = this.as_ptr() as *mut List_int__Node;
        (*this).next_ = n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct List_int__Iter {
    list_: *const List_int_,
    node_: *mut List_int__Node,
}
impl List_int__Iter {
    pub unsafe fn constructor_1(this: *mut Self, mut l: *const List_int_) {
        (&raw mut (*this).list_).write(l);
        (&raw mut (*this).node_).write((*l).head_);
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const List_int__Iter;
        return !(((*this).node_).is_null());
    }
    pub unsafe fn next(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut List_int__Iter;
        (*this).node_ = List_int__Node::get(LvalueRef::bind(&raw mut (*(*this).node_)));
    }
    pub unsafe fn key(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const List_int__Iter;
        return LvalueRef::bind(&(*(*this).node_).key);
    }
}
impl List_int_ {
    pub unsafe fn add(this: LvalueRef<Self>, k: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut List_int_;
        let k = k.as_ptr() as *const i32;
        (*this).head_ = {
            let _n: *mut List_int__Node = (*this).head_;
            List_int_::make(LvalueRef::bind(this), LvalueRef::bind(k), _n)
        };
    }
    unsafe fn make(
        this: LvalueRef<Self>,
        k: LvalueRef<Const<i32>>,
        mut n: *mut List_int__Node,
    ) -> *mut List_int__Node {
        let this = this.as_ptr() as *mut List_int_;
        let k = k.as_ptr() as *const i32;
        let mut r: *mut List_int__Node = {
            let __p: *mut List_int__Node = Box::leak(Box::new(<List_int__Node>::zero_init()));
            List_int__Node::constructor_1(__p, LvalueRef::bind(k));
            __p
        };
        List_int__Node::set(LvalueRef::bind(&raw mut (*r)), n);
        return r;
    }
}
impl Table {
    pub unsafe fn add(this: LvalueRef<Self>, mut i: i32) {
        let this = this.as_ptr() as *mut Table;
        List_int_::add(LvalueRef::bind(&raw mut (*this).list), LvalueRef::bind(&i));
    }
}
impl Table {
    pub unsafe fn sum(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Table;
        let mut s: i32 = 0;
        {
            object!(
                it,
                List_int__Iter::constructor_1(
                    (&raw mut (*this).list as *mut List_int_).cast_const()
                )
            );
            'loop_: while List_int__Iter::ok(LvalueRef::bind(&raw const it)) {
                'for_body: {
                    s = ((s) * (10))
                        + (*((List_int__Iter::key(LvalueRef::bind(&raw const it))).as_ptr()
                            as *const i32));
                }
                List_int__Iter::next(LvalueRef::bind(&raw mut it));
            }
        }
        return s;
    }
}
impl Edit {
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Edit;
        std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::clear ( LvalueRef::bind(&raw mut ( * this ) . gone . __base ) , ) ;
    }
}
impl Edit {
    pub unsafe fn move_(this: LvalueRef<Self>, mut level: i32, mut n: u64) {
        let this = this.as_ptr() as *mut Edit;
        let mut l: i32 = level;
        let mut m: u64 = n;
        {
            temporary!(__tmp_0: (i32, u64) = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).moved).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    make_pair_16(
                        &raw mut __tmp_0,
                        LvalueRef::bind(&mut l),
                        LvalueRef::bind(&mut m),
                    )
                ))
                .bind_rvalue(),
            )
        };
        {
            temporary!(__tmp_1: (i32, u64) = ZeroInitialization::zero_init());
            {
                let mut __v: (
                    std___cpp2rust_tree_iterator_std_pair_int__unsigned_long___true_,
                    bool,
                ) = ZeroInitialization::zero_init();
                {
                    let __object = &raw mut (*this).gone.__base;
                    temporary!(
                        __tmp_1,
                        make_pair_16(
                            &raw mut __tmp_1,
                            LvalueRef::bind(&mut l),
                            LvalueRef::bind(&mut m),
                        )
                    );
                    std___cpp2rust_tree_std_pair_int__unsigned_long___std_pair_int__unsigned_long___std___cpp2rust_key_of_set_std_pair_int__unsigned_long____std_less_std_pair_int__unsigned_long____std_allocator_std_pair_int__unsigned_long____true_::insert_38 ( LvalueRef::bind(__object) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_1 ) , )
                };
            }
        };
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
