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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false__
{
    type DifferenceType = isize;
    type ValueType = (Key, Mapped);
    type Pointer = *mut (Key, Mapped);
    type Reference = LvalueRef<(Key, Mapped)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true__
{
    type DifferenceType = isize;
    type ValueType = (Key, Mapped);
    type Pointer = *const (Key, Mapped);
    type Reference = LvalueRef<Const<(Key, Mapped)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_Key_ {
    __empty: u8,
}
impl std_less_Key_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Key>>,
        b: LvalueRef<Const<Key>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_Key_);
        let a = (a.as_ptr() as *const Key);
        let b = (b.as_ptr() as *const Key);
        return ({
            let _a: *const Key = a;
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
    allocator: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Key>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const Key);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_Key__Mapped__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_Key__Mapped__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
    args: LvalueRef<Const<(Key, Mapped)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    let args = (args.as_ptr() as *const (Key, Mapped));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_Key__Mapped__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_Key__Mapped__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
    args: RvalueRef<(Key, Mapped)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    let args = (args.as_ptr() as *mut (Key, Mapped));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_Key__Mapped__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_Key__Mapped__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_5(
    __return: *mut CxxAllocator<(Key, Mapped)>,
    allocator: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
    b: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
    b: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Key, Mapped)>>,
    other: LvalueRef<CxxAllocator<(Key, Mapped)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Key, Mapped)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Key, Mapped)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<(Key, Mapped)>>,
    other: LvalueRef<Const<CxxAllocator<(Key, Mapped)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Key, Mapped)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Key, Mapped)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_Key__Mapped_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_Key__Mapped_ {
    pub unsafe fn key(value: LvalueRef<Const<(Key, Mapped)>>) -> LvalueRef<Const<Key>> {
        let value = (value.as_ptr() as *const (Key, Mapped));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__,
    pub __allocator_: *mut CxxAllocator<(Key, Mapped)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Key, Mapped)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Key, Mapped)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__  = ( * this ) . __node_ ; __cpp2rust_delete_4 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped____ { position : <std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__Mapped____std_pair_const_Key__Mapped___std_allocator_std_pair_const_Key__Mapped___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Key, Mapped)>>) {
        let args = (args.as_ptr() as *const (Key, Mapped));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Key, Mapped)>) {
        let args = (args.as_ptr() as *mut (Key, Mapped));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<Key>>,
    ) {
        let key = (key.as_ptr() as *const Key);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Mapped::constructor_1(&raw mut (*&raw mut (*this).value).1);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Key, Mapped),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_Key__Mapped__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_Key__Mapped__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__)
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
    'loop_: while ((link) == ((*parent).left)) {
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
                __cpp2rust_tree_rotate_left_13(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_14(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Key, Mapped)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_Key__Mapped__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Key, Mapped) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_Key__Mapped__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__))
            .value as *mut (Key, Mapped));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_10((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ {
    type DifferenceType = isize;
    type ValueType = (Key, Mapped);
    type Pointer = *mut (Key, Mapped);
    type Reference = LvalueRef<(Key, Mapped)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_ {
    type DifferenceType = isize;
    type ValueType = (Key, Mapped);
    type Pointer = *const (Key, Mapped);
    type Reference = LvalueRef<Const<(Key, Mapped)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_17(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_Key_,
    allocator_: CxxAllocator<(Key, Mapped)>,
}
impl std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_Key_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_5 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let key = (key.as_ptr() as *const Key ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__find_81_struct_Key ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let key = (key.as_ptr() as *const Key ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__lower_bound_79_struct_Key ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); __cpp2rust_delete_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); if ( { let _a: *const CxxAllocator<(Key, Mapped)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Key, Mapped)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__  = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__new_75_struct_std_pair_const_struct_Key__struct_Mapped_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Key, Mapped) ) ) ) , ) ; std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Key >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_Key__Mapped_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Key__Mapped__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ ) ) . value ) , ) ).as_ptr() as *const Key ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let key = (key.as_ptr() as *const Key ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Key ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Key ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_Key__Mapped_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Key ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_Key__Mapped_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_Key__Mapped_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key ) ) , ) ;
;
;
std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Key__Mapped__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__new_75_const_struct_std_pair_const_struct_Key__struct_Mapped__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_Key__Mapped__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_struct_Key_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Key >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const Key ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_struct_Key__struct_Mapped__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Key, Mapped) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let args = (args.as_ptr() as *const (Key, Mapped) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_struct_Key__struct_Mapped_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Key, Mapped) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let args = (args.as_ptr() as *mut (Key, Mapped) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let key = (key.as_ptr() as *const Key ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Key ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let key = (key.as_ptr() as *const Key ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__lower_bound_79_struct_Key ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Key ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Key, Mapped)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Key, Mapped)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ >, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Key, Mapped)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Key, Mapped)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Key, Mapped)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Key, Mapped)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_Key__Mapped__value_compare {
    compare_: std_less_Key_,
}
impl std_map_Key__Mapped__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ { pub __base : std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ , }
impl Upcast<std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_> for std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ { unsafe fn upcast(__p: *mut std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ ) -> *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ) } }
impl Downcast<std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___> for std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_ ) -> *mut std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___  { (derived_ptr!(__p, std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___, __base) as *mut std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ ) } }
impl std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<Key>>,
    ) -> LvalueRef<Mapped> {
        let this = (this.as_ptr() as *mut std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ );
        let key = (key.as_ptr() as *const Key);
        return LvalueRef::bind({
            temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_3, std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ );
        std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ );
        std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_,
            bool,
        ),
        key: LvalueRef<Const<Key>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ );
        let key = (key.as_ptr() as *const Key);
        std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___::__try_emplace_12_const_struct_Key_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_struct_Key_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_,
            bool,
        ),
        key: LvalueRef<Const<Key>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ );
        let key = (key.as_ptr() as *const Key);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_Key__Mapped__  = ( { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__new_75_struct_std___cpp2rust_mapped_const_struct_Key_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
pub static mut default_constructions_18: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Key {
    pub order: i32,
    pub identity: i32,
}
pub unsafe fn operator_lt_0(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = (a.as_ptr() as *const Key);
    let b = (b.as_ptr() as *const Key);
    return (((*a).order) < ((*b).order));
}
pub unsafe fn operator_eq_19(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = (a.as_ptr() as *const Key);
    let b = (b.as_ptr() as *const Key);
    return (((*a).identity) == ((*b).identity));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Mapped {
    pub value: i32,
}
impl Mapped {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0);
        (*libcc2rs::LazyStatic::get(&raw mut default_constructions_18)).prefix_inc();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = true;
    let distinct_a: Key = Key {
        order: 1,
        identity: 7,
    };
    let distinct_b: Key = Key {
        order: 2,
        identity: 7,
    };
    ok = ((ok as i32)
        & (({
            let _a: *const Key = &distinct_a;
            operator_eq_19(LvalueRef::bind(_a), LvalueRef::bind(&distinct_b))
        }) as i32))
        != 0;
    object!(distinct, std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___::constructor_1());
    let a : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut distinct ) , LvalueRef ::bind ( & distinct_a ) , ) ).as_ptr() as *mut Mapped ) ) ;
    (*a).value = 11;
    let mut a_it : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut distinct . __base ) , LvalueRef ::bind ( & distinct_a ) , ) ;
    let mut a_value: *mut Mapped =
        (&mut (*std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_arrow(
            LvalueRef::bind(&raw const a_it),
        ))
        .1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18)) == (1)) as i32))
        != 0;
    let b : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut distinct ) , LvalueRef ::bind ( & distinct_b ) , ) ).as_ptr() as *mut Mapped ) ) ;
    (*b).value = 22;
    let mut b_it : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut distinct . __base ) , LvalueRef ::bind ( & distinct_b ) , ) ;
    ok = ((ok as i32)
        & (((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18)) == (2)) as i32))
        != 0;
    ok = ( ( ok as i32 ) & ( ( ( ( std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::size ( LvalueRef::bind(&raw const distinct . __base ) , ) ) == ( 2_usize ) ) ) as i32 ) ) != 0 ;
    ok = ((ok as i32) & (((a) != (b)) as i32)) != 0;
    ok = ((ok as i32) & (((((*a).value) == (11)) && (((*b).value) == (22))) as i32)) != 0;
    {
        temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ =
                    &a_it;
                temporary!(__tmp_5 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut distinct . __base ) , LvalueRef ::bind ( & distinct_a ) , ) );
                operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
            }) as i32))
            != 0
    };
    {
        temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ =
                    &b_it;
                temporary!(__tmp_6 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut distinct . __base ) , LvalueRef ::bind ( & distinct_b ) , ) );
                operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
            }) as i32))
            != 0
    };
    {
        temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ =
                    &b_it;
                temporary!(__tmp_7 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::end_21 ( LvalueRef::bind(&raw mut distinct . __base ) , ) );
                operator_ne_17(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
            }) as i32))
            != 0
    };
    ok = ( ( ok as i32 ) & ( ( ( ( ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(&raw const a_it ) , ) ) ).1 as *mut Mapped ) ) == ( a_value ) ) ) as i32 ) ) != 0 ;
    ok = ((ok as i32)
        & ((((*std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_arrow(
            LvalueRef::bind(&raw const a_it),
        ))
        .1
        .value)
            == (11)) as i32))
        != 0;
    ok = ((ok as i32)
        & (({
            let _a: *const Key = &distinct_a;
            operator_eq_19(LvalueRef::bind(_a), LvalueRef::bind(&distinct_b))
        }) as i32))
        != 0;
    let mut distinct_count: usize = 0_usize;
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::begin_18 ( LvalueRef::bind(&raw mut distinct . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::end_21 ( LvalueRef::bind(&raw mut distinct . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ =
                &__begin1;
            operator_ne_17(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let entry : *const (Key, Mapped) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Key, Mapped) ) ) ;
                if ((distinct_count) == (0_usize)) {
                    ok = ((ok as i32)
                        & (((((*entry).0.order) == (1)) && (((*entry).1.value) == (11))) as i32))
                        != 0;
                } else if ((distinct_count) == (1_usize)) {
                    ok = ((ok as i32)
                        & (((((*entry).0.order) == (2)) && (((*entry).1.value) == (22))) as i32))
                        != 0;
                }
                distinct_count.prefix_inc();
            }
            std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    ok = ((ok as i32) & (((distinct_count) == (2_usize)) as i32)) != 0;
    let equivalent_a: Key = Key {
        order: 3,
        identity: 8,
    };
    let equivalent_b: Key = Key {
        order: 3,
        identity: 9,
    };
    ok = ((ok as i32)
        & (!({
            let _a: *const Key = &equivalent_a;
            operator_eq_19(LvalueRef::bind(_a), LvalueRef::bind(&equivalent_b))
        }) as i32))
        != 0;
    object!(equivalent, std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___::constructor_1());
    let before_equivalent: i32 = (*libcc2rs::LazyStatic::get(&raw mut default_constructions_18));
    let first : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut equivalent ) , LvalueRef ::bind ( & equivalent_a ) , ) ).as_ptr() as *mut Mapped ) ) ;
    (*first).value = 31;
    let mut first_it : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut equivalent . __base ) , LvalueRef ::bind ( & equivalent_a ) , ) ;
    let mut first_value: *mut Mapped =
        (&mut (*std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_arrow(
            LvalueRef::bind(&raw const first_it),
        ))
        .1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18))
            == ((before_equivalent) + (1))) as i32))
        != 0;
    let second : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut equivalent ) , LvalueRef ::bind ( & equivalent_b ) , ) ).as_ptr() as *mut Mapped ) ) ;
    let reused: bool = ((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18))
        == ((before_equivalent) + (1)));
    ok = ((ok as i32) & (reused as i32)) != 0;
    ok = ( ( ok as i32 ) & ( ( ( ( std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::size ( LvalueRef::bind(&raw const equivalent . __base ) , ) ) == ( 1_usize ) ) ) as i32 ) ) != 0 ;
    if reused {
        {
            temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & (({
                    let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = & first_it ;
                    temporary!(__tmp_8 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::end_21 ( LvalueRef::bind(&raw mut equivalent . __base ) , ) );
                    operator_ne_17(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
                }) as i32))
                != 0
        };
        ok = ((ok as i32) & (((first) == (second)) as i32)) != 0;
        {
            temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & (({
                    let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = & first_it ;
                    temporary!(__tmp_9 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut equivalent . __base ) , LvalueRef ::bind ( & equivalent_a ) , ) );
                    operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
                }) as i32))
                != 0
        };
        {
            temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & (({
                    let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = & first_it ;
                    temporary!(__tmp_10 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut equivalent . __base ) , LvalueRef ::bind ( & equivalent_b ) , ) );
                    operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
                }) as i32))
                != 0
        };
        ok = ( ( ok as i32 ) & ( ( ( ( ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(&raw const first_it ) , ) ) ).1 as *mut Mapped ) ) == ( first_value ) ) ) as i32 ) ) != 0 ;
        ok = ( ( ok as i32 ) & ( ( ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(&raw const first_it ) , ) ) ).1 . value ) == ( 31 ) ) ) && ( ( ( ( * second ) . value ) == ( 31 ) ) ) ) as i32 ) ) != 0 ;
        let mut equivalent_count: usize = 0_usize;
        {
            let mut __begin2 : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::begin_18 ( LvalueRef::bind(&raw mut equivalent . __base ) , ) ;
            let mut __end2 : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::end_21 ( LvalueRef::bind(&raw mut equivalent . __base ) , ) ;
            'loop_: while ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ =
                    &__begin2;
                operator_ne_17(LvalueRef::bind(_a), LvalueRef::bind(&__end2))
            }) {
                'for_body: {
                    let entry : *const (Key, Mapped) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin2 ) , ) ).as_ptr() as *mut (Key, Mapped) ) ) ;
                    ok = ((ok as i32)
                        & (((((*entry).0.order) == (3)) && (((*entry).1.value) == (31))) as i32))
                        != 0;
                    equivalent_count.prefix_inc();
                }
                std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_inc_6(
                    LvalueRef::bind(&raw mut __begin2),
                );
            }
        }
        ok = ((ok as i32) & (((equivalent_count) == (1_usize)) as i32)) != 0;
    }
    ok = ((ok as i32)
        & (!({
            let _a: *const Key = &equivalent_a;
            operator_eq_19(LvalueRef::bind(_a), LvalueRef::bind(&equivalent_b))
        }) as i32))
        != 0;
    let later_key: Key = Key {
        order: 4,
        identity: 10,
    };
    let later : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut equivalent ) , LvalueRef ::bind ( & later_key ) , ) ).as_ptr() as *mut Mapped ) ) ;
    (*later).value = 41;
    ok = ((ok as i32)
        & (((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18))
            == ((before_equivalent) + (2))) as i32))
        != 0;
    ok = ( ( ok as i32 ) & ( ( ( ( std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::size ( LvalueRef::bind(&raw const equivalent . __base ) , ) ) == ( 2_usize ) ) ) as i32 ) ) != 0 ;
    if reused {
        {
            temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & (({
                    let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_  = & first_it ;
                    temporary!(__tmp_11 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut equivalent . __base ) , LvalueRef ::bind ( & equivalent_a ) , ) );
                    operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
                }) as i32))
                != 0
        };
        ok = ( ( ok as i32 ) & ( ( ( ( ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(&raw const first_it ) , ) ) ).1 as *mut Mapped ) ) == ( first_value ) ) ) as i32 ) ) != 0 ;
        ok = ( ( ok as i32 ) & ( ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(&raw const first_it ) , ) ) ).1 . value ) == ( 31 ) ) ) as i32 ) ) != 0 ;
    }
    let matching_a: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_b: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_c: Key = Key {
        order: 6,
        identity: 6,
    };
    let before_matching: i32 = (*libcc2rs::LazyStatic::get(&raw mut default_constructions_18));
    object!(matching, std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___::constructor_1());
    let matched : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut matching ) , LvalueRef ::bind ( & matching_a ) , ) ).as_ptr() as *mut Mapped ) ) ;
    (*matched).value = 51;
    let mut matched_it : std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut matching . __base ) , LvalueRef ::bind ( & matching_a ) , ) ;
    let mut matched_value: *mut Mapped =
        (&mut (*std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_arrow(
            LvalueRef::bind(&raw const matched_it),
        ))
        .1 as *mut Mapped);
    ok = ((ok as i32)
        & (((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18))
            == ((before_matching) + (1))) as i32))
        != 0;
    let matched_again : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut matching ) , LvalueRef ::bind ( & matching_b ) , ) ).as_ptr() as *mut Mapped ) ) ;
    ok = ((ok as i32)
        & (((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18))
            == ((before_matching) + (1))) as i32))
        != 0;
    ok = ( ( ok as i32 ) & ( ( ( ( std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::size ( LvalueRef::bind(&raw const matching . __base ) , ) ) == ( 1_usize ) ) ) as i32 ) ) != 0 ;
    ok = ((ok as i32) & (((matched) == (matched_again)) as i32)) != 0;
    {
        temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ =
                    &matched_it;
                temporary!(__tmp_12 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut matching . __base ) , LvalueRef ::bind ( & matching_b ) , ) );
                operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_12))
            }) as i32))
            != 0
    };
    ok = ( ( ok as i32 ) & ( ( ( ( ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(&raw const matched_it ) , ) ) ).1 as *mut Mapped ) ) == ( matched_value ) ) ) as i32 ) ) != 0 ;
    ok = ((ok as i32)
        & ((((*std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_arrow(
            LvalueRef::bind(&raw const matched_it),
        ))
        .1
        .value)
            == (51)) as i32))
        != 0;
    let other : *mut Mapped = & mut ( * ((std_map_Key__Mapped__std_less_Key___std_allocator_std_pair_const_Key__Mapped___ :: operator_index_3 ( LvalueRef::bind(&raw mut matching ) , LvalueRef ::bind ( & matching_c ) , ) ).as_ptr() as *mut Mapped ) ) ;
    (*other).value = 61;
    ok = ((ok as i32)
        & (((*libcc2rs::LazyStatic::get(&raw mut default_constructions_18))
            == ((before_matching) + (2))) as i32))
        != 0;
    ok = ( ( ok as i32 ) & ( ( ( ( std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::size ( LvalueRef::bind(&raw const matching . __base ) , ) ) == ( 2_usize ) ) ) as i32 ) ) != 0 ;
    {
        temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ =
                    &matched_it;
                temporary!(__tmp_13 = std___cpp2rust_tree_Key__std_pair_const_Key__Mapped___std___cpp2rust_key_of_map_Key__Mapped___std_less_Key___std_allocator_std_pair_const_Key__Mapped____true_::find_54 ( LvalueRef::bind(&raw mut matching . __base ) , LvalueRef ::bind ( & matching_a ) , ) );
                operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_13))
            }) as i32))
            != 0
    };
    ok = ( ( ok as i32 ) & ( ( ( ( ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ :: operator_arrow ( LvalueRef::bind(&raw const matched_it ) , ) ) ).1 as *mut Mapped ) ) == ( matched_value ) ) ) as i32 ) ) != 0 ;
    ok = ((ok as i32)
        & ((((*std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_::operator_arrow(
            LvalueRef::bind(&raw const matched_it),
        ))
        .1
        .value)
            == (51)) as i32))
        != 0;
    return if ok { 0 } else { 1 };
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_
{
    type IndirectionResult = LvalueRef<(Key, Mapped)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Key, Mapped)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Key, Mapped))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Mapped {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Mapped {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__Mapped___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut default_constructions_18);
}
