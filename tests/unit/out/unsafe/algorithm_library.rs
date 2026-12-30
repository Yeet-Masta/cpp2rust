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
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<i32>>) {
        let container = (container.as_ptr() as *mut CxxVector<i32>);
        (&raw mut (*this).container_).write((container));
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        let value = (value.as_ptr() as *const i32);
        CxxVector::push_back(((*this).container_).bind_lvalue(), (*value));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = (container.as_ptr() as *mut CxxVector<i32>);
    return {
        let mut __v: std_back_insert_iterator_std_vector_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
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
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_1(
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
pub unsafe fn __cpp2rust_tree_previous_2(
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
pub unsafe fn __cpp2rust_tree_replace_3(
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
pub unsafe fn __cpp2rust_tree_rotate_left_4(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_3(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_5(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_3(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_6(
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
                __cpp2rust_tree_rotate_left_4(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_5(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_5(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_4(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
            .value as *mut (i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_previous_2((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_7(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_2 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_6 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
let mut header : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
( * this ) . header_ = ( * other ) . header_ ;
( * this ) . size_ = ( * other ) . size_ ;
( * other ) . header_ = header ;
( * other ) . size_ = 0_usize ;
( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ) -> *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  { (derived_ptr!(__p, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base) as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_0, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub a: i32,
    pub n: Vec<libc::c_char>,
}
impl P {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).a) < ((*o).a));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).a) == ((*o).a));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = (_a0.as_ptr() as *mut P);
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).n).write(std::mem::replace((&mut (*_a0).n), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(0_i32);
        (&raw mut (*this).n).write(vec![0]);
    }
}
pub unsafe fn pr_8(mut t: *const libc::c_char, c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = (c.as_ptr() as *const CxxVector<i32>);
    libc::printf(c"%s:".as_ptr() as *const libc::c_char, (t));
    {
        let mut __begin0: RandomAccessIterator<i32> = (*c).begin();
        let mut __end0: RandomAccessIterator<i32> = (*c).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let x: *const i32 = &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const()))
                .as_ptr() as *const i32));
            libc::printf(c" %d".as_ptr() as *const libc::c_char, ((*x) as i32));
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn odd_9(mut x: i32) -> bool {
    return (((x) % (2)) != (0));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3, 4, 5, 6, 7, 8, 9, 10,]) as *const i32),
            10
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_1 = (v).begin());
                temporary!(
                    __tmp_2,
                    Addition::addition(
                        (&raw mut __tmp_2),
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(3_isize)).bind_lvalue_const()
                    )
                );
                temporary!(__tmp_3 = (v).end());
                rotate_10(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_1),
                    ParameterObject::bind(&mut __tmp_2),
                    ParameterObject::bind(&mut __tmp_3),
                )
            });
        }
    };
    pr_8(c"rot".as_ptr(), LvalueRef::bind(&v));
    object!(m, (RandomAccessIterator<i32>), |m| {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4 = (v).begin());
            temporary!(__tmp_5 = (v).end());
            partition_11(
                m,
                ParameterObject::bind(&mut __tmp_4),
                ParameterObject::bind(&mut __tmp_5),
                Some(odd_9 as unsafe fn(i32) -> bool),
            )
        })
    });
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ((match ((temporary!(__tmp_7 = (v).begin()) as *const RandomAccessIterator<i32>),) {
                (__tmp_6,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut m).bind_lvalue_const(),
                        (__tmp_6).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32),
        )
    };
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_8 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_9 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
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
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_10 = (v).begin());
                temporary!(__tmp_11 = (v).end());
                stable_partition_12(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_10),
                    ParameterObject::bind(&mut __tmp_11),
                    Some(odd_9 as unsafe fn(i32) -> bool),
                )
            });
        }
    };
    pr_8(c"sp".as_ptr(), LvalueRef::bind(&v));
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_12 = (v).begin());
            temporary!(__tmp_13 = (v).end());
            make_heap_13(
                ParameterObject::bind(&mut __tmp_12),
                ParameterObject::bind(&mut __tmp_13),
            )
        })
    };
    CxxVector::push_back((&mut v).bind_lvalue(), (42));
    {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_14 = (v).begin());
            temporary!(__tmp_15 = (v).end());
            push_heap_14(
                ParameterObject::bind(&mut __tmp_14),
                ParameterObject::bind(&mut __tmp_15),
            )
        })
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*(v).front()));
    {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_16 = (v).begin());
            temporary!(__tmp_17 = (v).end());
            pop_heap_15(
                ParameterObject::bind(&mut __tmp_16),
                ParameterObject::bind(&mut __tmp_17),
            )
        })
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*(v).back()));
    CxxVector::pop_back((&mut v).bind_lvalue());
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_18 = (v).begin());
            temporary!(__tmp_19 = (v).end());
            sort_heap_16(
                ParameterObject::bind(&mut __tmp_18),
                ParameterObject::bind(&mut __tmp_19),
            )
        })
    };
    pr_8(c"heap".as_ptr(), LvalueRef::bind(&v));
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 3, 5, 7,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([3, 4, 5, 6,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(o, (CxxVector<i32>), |o| Constructor::construct((o), ()));
    {
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_20 = (a).begin());
            temporary!(__tmp_21 = (a).end());
            temporary!(__tmp_22 = (b).begin());
            temporary!(__tmp_23 = (b).end());
            set_union_17(
                ParameterObject::bind(&mut __tmp_20),
                ParameterObject::bind(&mut __tmp_21),
                ParameterObject::bind(&mut __tmp_22),
                ParameterObject::bind(&mut __tmp_23),
                back_inserter_0(LvalueRef::bind(&mut o)),
            )
        })
    };
    pr_8(c"un".as_ptr(), LvalueRef::bind(&o));
    CxxVector::clear((&mut o).bind_lvalue());
    {
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_24 = (a).begin());
            temporary!(__tmp_25 = (a).end());
            temporary!(__tmp_26 = (b).begin());
            temporary!(__tmp_27 = (b).end());
            set_intersection_18(
                ParameterObject::bind(&mut __tmp_24),
                ParameterObject::bind(&mut __tmp_25),
                ParameterObject::bind(&mut __tmp_26),
                ParameterObject::bind(&mut __tmp_27),
                back_inserter_0(LvalueRef::bind(&mut o)),
            )
        })
    };
    pr_8(c"in".as_ptr(), LvalueRef::bind(&o));
    CxxVector::clear((&mut o).bind_lvalue());
    {
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_28 = (a).begin());
            temporary!(__tmp_29 = (a).end());
            temporary!(__tmp_30 = (b).begin());
            temporary!(__tmp_31 = (b).end());
            merge_19(
                ParameterObject::bind(&mut __tmp_28),
                ParameterObject::bind(&mut __tmp_29),
                ParameterObject::bind(&mut __tmp_30),
                ParameterObject::bind(&mut __tmp_31),
                back_inserter_0(LvalueRef::bind(&mut o)),
            )
        })
    };
    pr_8(c"mg".as_ptr(), LvalueRef::bind(&o));
    CxxVector::clear((&mut o).bind_lvalue());
    {
        temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_32 = (v).begin());
            temporary!(__tmp_33 = (v).end());
            copy_if_20(
                ParameterObject::bind(&mut __tmp_32),
                ParameterObject::bind(&mut __tmp_33),
                back_inserter_0(LvalueRef::bind(&mut o)),
                FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                    unsafe {
                        return ((x) > (5));
                    }
                }),
            )
        })
    };
    pr_8(c"ci".as_ptr(), LvalueRef::bind(&o));
    let mut arr: [i32; 3] = [3, 1, 2];
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            let _first: *mut i32 = arr.as_mut_ptr();
            let _last: *mut i32 = arr.as_mut_ptr().offset((3) as isize);
            next_permutation_21(_first, _last)
        })
    {
        __do_while = false;
        libc::printf(
            c"%d%d%d ".as_ptr() as *const libc::c_char,
            (arr[(0) as usize]),
            (arr[(1) as usize]),
            (arr[(2) as usize]),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(ps, (CxxVector<P>), |ps| {
        temporary!(__tmp_34: [ P ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            (ps),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_34 = [
                        P {
                            a: 3,
                            n: std::slice::from_raw_parts(
                                (c"c".as_ptr()),
                                (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        },
                        P {
                            a: 1,
                            n: std::slice::from_raw_parts(
                                (c"a".as_ptr()),
                                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        },
                        P {
                            a: 2,
                            n: std::slice::from_raw_parts(
                                (c"b".as_ptr()),
                                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        },
                    ]
                ) as *const P),
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_35: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_35 = (ps).begin());
            temporary!(__tmp_36 = (ps).end());
            sort_22(
                ParameterObject::bind(&mut __tmp_35),
                ParameterObject::bind(&mut __tmp_36),
                FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(
                    |x: LvalueRef<Const<P>>, y: LvalueRef<Const<P>>| -> bool {
                        unsafe {
                            let x = (x.as_ptr() as *const P);
                            let y = (y.as_ptr() as *const P);
                            return ((*x).n).compare_chars(((*y).n).chars()).is_gt();
                        }
                    },
                ),
            )
        })
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (ps).begin();
        let mut __end1: RandomAccessIterator<P> = (ps).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(c"%s".as_ptr() as *const libc::c_char, (((*p).n).as_ptr()));
        }
    }
    object!(it, (RandomAccessIterator<P>), |it| {
        temporary!(__tmp_37: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_37 = (ps).begin());
            temporary!(__tmp_38 = (ps).end());
            find_if_23(
                it,
                ParameterObject::bind(&mut __tmp_37),
                ParameterObject::bind(&mut __tmp_38),
                FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(|p: LvalueRef<Const<P>>| -> bool {
                    unsafe {
                        let p = (p.as_ptr() as *const P);
                        return (((*p).a) == (2));
                    }
                }),
            )
        })
    });
    libc::printf(
        c" %s\n".as_ptr() as *const libc::c_char,
        (((*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).n).as_ptr()),
    );
    {
        temporary!(__tmp_39: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_39 = (ps).begin());
            temporary!(
                __tmp_40,
                Addition::addition(
                    (&raw mut __tmp_40),
                    (&mut ((ps).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_41 = (ps).end());
            partial_sort_24(
                ParameterObject::bind(&mut __tmp_39),
                ParameterObject::bind(&mut __tmp_40),
                ParameterObject::bind(&mut __tmp_41),
            )
        })
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (((*(ps).element((0_usize))).n).as_ptr()),
    );
    {
        temporary!(__tmp_44: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (&mut ps).bind_lvalue(),
            (temporary!(
                __tmp_42,
                Constructor::construct(
                    (&raw mut __tmp_42),
                    ((temporary!(
                        __tmp_43,
                        ({
                            temporary!(__tmp_44 = (ps).begin());
                            temporary!(__tmp_45 = (ps).end());
                            remove_if_25(
                                &raw mut __tmp_43,
                                ParameterObject::bind(&mut __tmp_44),
                                ParameterObject::bind(&mut __tmp_45),
                                FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(
                                    |p: LvalueRef<Const<P>>| -> bool {
                                        unsafe {
                                            let p = (p.as_ptr() as *const P);
                                            return (((*p).a) == (1));
                                        }
                                    },
                                ),
                            )
                        })
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_46,
                Constructor::construct(
                    (&raw mut __tmp_46),
                    ((&mut ((ps).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, ((ps).size()));
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_47: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_47 = RandomAccessIterator::Vec((s).as_mut_ptr()));
            temporary!(__tmp_48 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1)));
            reverse_26(
                ParameterObject::bind(&mut __tmp_47),
                ParameterObject::bind(&mut __tmp_48),
            )
        })
    };
    {
        temporary!(__tmp_49: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_52: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_49 = RandomAccessIterator::Vec((s).as_mut_ptr()));
            temporary!(__tmp_50 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1)));
            temporary!(__tmp_51 = ('l' as libc::c_char));
            temporary!(__tmp_52 = ('L' as libc::c_char));
            replace_27(
                ParameterObject::bind(&mut __tmp_49),
                ParameterObject::bind(&mut __tmp_50),
                LvalueRef::bind(&mut __tmp_51),
                LvalueRef::bind(&mut __tmp_52),
            )
        })
    };
    {
        temporary!(__tmp_53: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_54: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: libc::c_char = ZeroInitialization::zero_init());
        libc::printf(
            c"%s %d\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
            (({
                temporary!(__tmp_53 = RandomAccessIterator::Vec((s).as_mut_ptr()));
                temporary!(
                    __tmp_54 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1))
                );
                temporary!(__tmp_55 = ('L' as libc::c_char));
                count_28(
                    ParameterObject::bind(&mut __tmp_53),
                    ParameterObject::bind(&mut __tmp_54),
                    LvalueRef::bind(&mut __tmp_55),
                )
            }) as i32),
        )
    };
    object!(j, (Vec<libc::c_char>), |j| {
        temporary!(__tmp_56: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_57: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_58: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_56 = (ps).begin());
            temporary!(__tmp_57 = (ps).end());
            temporary!(
                __tmp_58 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            accumulate_29(
                j,
                ParameterObject::bind(&mut __tmp_56),
                ParameterObject::bind(&mut __tmp_57),
                ParameterObject::bind(&mut __tmp_58),
                FnPtr::<
                    fn(
                        *mut Vec<libc::c_char>,
                        ParameterObject<Vec<libc::c_char>>,
                        LvalueRef<Const<P>>,
                    ),
                >::new(
                    |__return: *mut Vec<libc::c_char>,
                     acc: ParameterObject<Vec<libc::c_char>>,
                     p: LvalueRef<Const<P>>| {
                        unsafe {
                            let acc = (acc.as_ptr() as *mut Vec<libc::c_char>);
                            let p = (p.as_ptr() as *const P);
                            __return.write({
                                let mut __s = ((*acc).clone());
                                __s.append_chars(((*p).n).chars());
                                __s
                            });
                            return;
                        }
                    },
                ),
            )
        })
    });
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((j).as_ptr()));
    {
        temporary!(__tmp_60: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_59: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_61: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_64: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_65: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_59 = CxxInitializerList::new(
                        (temporary!(__tmp_60 = [4, 2, 8,]) as *const i32),
                        3
                    )
                );
                min_30(ParameterObject::bind(&mut __tmp_59))
            }),
            ({
                temporary!(
                    __tmp_61 = CxxInitializerList::new(
                        (temporary!(__tmp_62 = [4, 2, 8,]) as *const i32),
                        3
                    )
                );
                max_31(ParameterObject::bind(&mut __tmp_61))
            }),
            (*(({
                temporary!(__tmp_63 = 15);
                temporary!(__tmp_64 = 0);
                temporary!(__tmp_65 = 10);
                clamp_32(
                    LvalueRef::bind(&mut __tmp_63),
                    LvalueRef::bind(&mut __tmp_64),
                    LvalueRef::bind(&mut __tmp_65),
                )
            })
            .as_ptr() as *const i32)),
        )
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (gcd_33(12, 18)),
        (lcm_34(4, 6)),
    );
    object!(
        mm,
        ((RandomAccessIterator<i32>, RandomAccessIterator<i32>)),
        |mm| {
            temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_66 = (a).begin());
                temporary!(__tmp_67 = (a).end());
                minmax_element_35(
                    mm,
                    ParameterObject::bind(&mut __tmp_66),
                    ParameterObject::bind(&mut __tmp_67),
                )
            })
        }
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*((Indirection::indirection((&mut (mm).0).bind_lvalue_const())).as_ptr() as *mut i32)),
        (*((Indirection::indirection((&mut (mm).1).bind_lvalue_const())).as_ptr() as *mut i32)),
    );
    {
        temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_73: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_75: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_76: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_68 = (a).begin());
                temporary!(__tmp_69 = (a).end());
                temporary!(__tmp_70 = (b).begin());
                inner_product_36(
                    ParameterObject::bind(&mut __tmp_68),
                    ParameterObject::bind(&mut __tmp_69),
                    ParameterObject::bind(&mut __tmp_70),
                    0,
                )
            }),
            (({
                temporary!(__tmp_71 = (a).begin());
                temporary!(__tmp_72 = (a).end());
                temporary!(__tmp_73 = (b).begin());
                equal_37(
                    ParameterObject::bind(&mut __tmp_71),
                    ParameterObject::bind(&mut __tmp_72),
                    ParameterObject::bind(&mut __tmp_73),
                )
            }) as i32),
            (({
                temporary!(__tmp_74 = (a).begin());
                temporary!(__tmp_75 = (a).end());
                temporary!(__tmp_76 = 5);
                binary_search_38(
                    ParameterObject::bind(&mut __tmp_74),
                    ParameterObject::bind(&mut __tmp_75),
                    LvalueRef::bind(&mut __tmp_76),
                )
            }) as i32),
        )
    };
    object!(
        er,
        ((RandomAccessIterator<i32>, RandomAccessIterator<i32>)),
        |er| {
            temporary!(__tmp_77: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_78: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_77 = (o).begin());
                temporary!(__tmp_78 = (o).end());
                temporary!(__tmp_79 = 7);
                equal_range_39(
                    er,
                    ParameterObject::bind(&mut __tmp_77),
                    ParameterObject::bind(&mut __tmp_78),
                    LvalueRef::bind(&mut __tmp_79),
                )
            })
        }
    );
    {
        temporary!(__tmp_80: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_81: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(
                    __tmp_80,
                    Constructor::construct(
                        (&raw mut __tmp_80),
                        ((&mut (er).0).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_81,
                    Constructor::construct(
                        (&raw mut __tmp_81),
                        ((&mut (er).1).bind_lvalue_const(),)
                    )
                );
                distance_40(
                    ParameterObject::bind(&mut __tmp_80),
                    ParameterObject::bind(&mut __tmp_81),
                )
            }) as i32),
        )
    };
    object!(
        mp,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        temporary!(__tmp_82: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_82 = 1 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut mp ) , RvalueRef ::bind ( & mut __tmp_82 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 2
    };
    {
        temporary!(__tmp_83: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_83 = 5 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut mp ) , RvalueRef ::bind ( & mut __tmp_83 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 6
    };
    let mut mi: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ({
        let _first: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut mp . __base ) , ) ;
        let _last: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut mp . __base ) , ) ;
        find_if_41(
            _first,
            _last,
            FnPtr::<fn(LvalueRef<Const<(i32, i32)>>) -> bool>::new(
                |p: LvalueRef<Const<(i32, i32)>>| -> bool {
                    unsafe {
                        let p = (p.as_ptr() as *const (i32, i32));
                        return (((*p).1) == (6));
                    }
                },
            ),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const mi),
        ))
        .0),
    );
    {
        temporary!(__tmp_84: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_84 = next_42 ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut mp . __base ) , ) , 1_isize , ) ) ) ) ) , ) ) ).1 ) , )
    };
    object!(f, (CxxVector<i32>), |f| Constructor::construct(
        (f),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_85: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_86: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_85 = (f).begin());
                temporary!(__tmp_86 = 9);
                fill_n_43(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_85),
                    2,
                    LvalueRef::bind(&mut __tmp_86),
                )
            });
        }
    };
    let mut g: i32 = 0;
    {
        temporary!(__tmp_87: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_87,
                Addition::addition(
                    (&raw mut __tmp_87),
                    (&mut ((f).begin())).bind_lvalue_const(),
                    (&(2_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_88 = (f).end());
            generate_44(
                ParameterObject::bind(&mut __tmp_87),
                ParameterObject::bind(&mut __tmp_88),
                lambda!(
                    {
                        let g: *mut i32 = &mut g;
                    },
                    || -> i32 {
                        return (*(*g).prefix_inc());
                    }
                ),
            )
        })
    };
    pr_8(c"fg".as_ptr(), LvalueRef::bind(&f));
    {
        temporary!(__tmp_89: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_90: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_89 = (f).begin());
                temporary!(__tmp_90 = (f).end());
                temporary!(__tmp_91 = (f).begin());
                partial_sum_45(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_89),
                    ParameterObject::bind(&mut __tmp_90),
                    ParameterObject::bind(&mut __tmp_91),
                )
            });
        }
    };
    pr_8(c"ps".as_ptr(), LvalueRef::bind(&f));
    {
        temporary!(__tmp_92: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_93: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_92 = (f).begin());
                temporary!(__tmp_93 = (f).end());
                is_sorted_46(
                    ParameterObject::bind(&mut __tmp_92),
                    ParameterObject::bind(&mut __tmp_93),
                )
            }) as i32),
        )
    };
    {
        temporary!(__tmp_94: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_95: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_96: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_94 = (v).begin());
            temporary!(
                __tmp_95,
                Addition::addition(
                    (&raw mut __tmp_95),
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(2_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_96 = (v).end());
            nth_element_47(
                ParameterObject::bind(&mut __tmp_94),
                ParameterObject::bind(&mut __tmp_95),
                ParameterObject::bind(&mut __tmp_96),
            )
        })
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(v).element((2_usize))),
    );
    {
        temporary!(__tmp_97: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_98: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_99: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_97 = (a).begin());
                temporary!(__tmp_98 = (a).end());
                temporary!(__tmp_99 = (b).begin());
                swap_ranges_48(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_97),
                    ParameterObject::bind(&mut __tmp_98),
                    ParameterObject::bind(&mut __tmp_99),
                )
            });
        }
    };
    pr_8(c"sr".as_ptr(), LvalueRef::bind(&a));
    {
        temporary!(__tmp_100: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_102: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_103: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_100 = (a).begin());
                temporary!(__tmp_101 = (a).end());
                temporary!(__tmp_102 = (b).begin());
                temporary!(__tmp_103 = (b).end());
                lexicographical_compare_49(
                    ParameterObject::bind(&mut __tmp_100),
                    ParameterObject::bind(&mut __tmp_101),
                    ParameterObject::bind(&mut __tmp_102),
                    ParameterObject::bind(&mut __tmp_103),
                )
            }) as i32),
        )
    };
    return 0;
}
pub unsafe fn advance_by_50(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it = (it.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    'loop_: while ((n) > (0_i64)) {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(&raw mut (*it)),
            );
        }
        n.prefix_dec();
    }
    'loop_: while ((n) < (0_i64)) {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_dec_8(
                LvalueRef::bind(&raw mut (*it)),
            );
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_by_51(
    it: LvalueRef<RandomAccessIterator<i32>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<i32>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_52(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<i32>);
    advance_by_51(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_53(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    advance_by_50(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn distance_between_54(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_40(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_104: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_105: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_104,
                Constructor::construct((&raw mut __tmp_104), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_105,
                Constructor::construct((&raw mut __tmp_105), ((last).bind_lvalue_const(),))
            );
            distance_between_54(
                ParameterObject::bind(&mut __tmp_104),
                ParameterObject::bind(&mut __tmp_105),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn next_42(
    mut it: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    mut n: isize,
) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    advance_53(LvalueRef::bind(&mut it), (n as i64));
    return it;
}
pub unsafe fn find_if_23(
    __return: *mut RandomAccessIterator<P>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_if_41(
    mut first: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    mut last: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    mut pred: FnPtr<fn(LvalueRef<Const<(i32, i32)>>) -> bool>,
) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    'loop_: while ({
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = &first;
        operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) && (!(pred.call(LvalueRef::bind(
        &(*((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_deref(
            LvalueRef::bind(&raw const first),
        ))
        .as_ptr() as *mut (i32, i32))),
    )))) {
        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
            LvalueRef::bind(&raw mut first),
        );
    }
    return first;
}
pub unsafe fn count_28(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    value: LvalueRef<Const<libc::c_char>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let value = (value.as_ptr() as *const libc::c_char);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)) as i32)
                == ((*value) as i32))
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn equal_37(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))
                == (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return true;
}
pub unsafe fn copy_if_20(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    mut pred: FnPtr<fn(i32) -> bool>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call(
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
            ) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(&raw mut out),
                );
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn swap_ranges_48(
    __return: *mut RandomAccessIterator<i32>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            swap(
                ((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32)
                    .bind_lvalue(),
                ((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32)
                    .bind_lvalue(),
            );
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first2).bind_rvalue(),));
    return;
}
pub unsafe fn replace_27(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    old_value: LvalueRef<Const<libc::c_char>>,
    new_value: LvalueRef<Const<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let old_value = (old_value.as_ptr() as *const libc::c_char);
    let new_value = (new_value.as_ptr() as *const libc::c_char);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)) as i32)
                == ((*old_value) as i32))
            {
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char)) = (*new_value);
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn fill_n_43(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut n: i32,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                    (*value);
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn generate_44(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut gen_: FnPtr<fn() -> i32>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                (gen_.call()).clone();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn remove_if_25(
    __return: *mut RandomAccessIterator<P>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(
        out,
        (RandomAccessIterator<P>),
        |out| Constructor::construct((out), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(pred.call(LvalueRef::bind(
                &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
            ))) {
                ({
                    let _arg0: *mut P =
                        &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    assign!(
                        (*((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                            as *mut P)) = RvalueRef(*_arg0)
                    )
                });
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn reverse_55(mut first: *mut i32, mut last: *mut i32) {
    'loop_: while ((first) != (last)) {
        last.prefix_dec();
        if ((first) == (last)) {
            return;
        }
        swap((first).bind_lvalue(), (last).bind_lvalue());
        first.prefix_inc();
    }
}
pub unsafe fn reverse_26(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
        if Cpp17EqualityComparable::is_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            return;
        }
        swap(
            ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut libc::c_char)
                .bind_lvalue(),
            ((Indirection::indirection((last).bind_lvalue_const())).as_ptr() as *mut libc::c_char)
                .bind_lvalue(),
        );
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn rotate_10(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let middle = (middle.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (middle).bind_lvalue_const())
    {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal((middle).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(write, (RandomAccessIterator<i32>), |write| {
        Constructor::construct((write), ((first).bind_lvalue_const(),))
    });
    object!(next_read, (RandomAccessIterator<i32>), |next_read| {
        Constructor::construct((next_read), ((first).bind_lvalue_const(),))
    });
    {
        object!(read, (RandomAccessIterator<i32>), |read| {
            Constructor::construct((read), ((middle).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut read).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (&mut write).bind_lvalue_const(),
                    (&mut next_read).bind_lvalue_const(),
                ) {
                    CopyAssignable::copy_assign(
                        (&mut next_read).bind_lvalue(),
                        (&mut read).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                swap(
                    ((Indirection::indirection((&mut write).bind_lvalue_const())).as_ptr()
                        as *mut i32)
                        .bind_lvalue(),
                    ((Indirection::indirection((&mut read).bind_lvalue_const())).as_ptr()
                        as *mut i32)
                        .bind_lvalue(),
                );
                PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
            }
            PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_106: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_107: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_108: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_106,
                    Constructor::construct(
                        (&raw mut __tmp_106),
                        ((&mut write).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_107,
                    Constructor::construct(
                        (&raw mut __tmp_107),
                        ((&mut next_read).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_108,
                    Constructor::construct((&raw mut __tmp_108), ((last).bind_lvalue_const(),))
                );
                rotate_10(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_106),
                    ParameterObject::bind(&mut __tmp_107),
                    ParameterObject::bind(&mut __tmp_108),
                )
            });
        }
    };
    Constructor::construct((__return), ((&mut write).bind_rvalue(),));
    return;
}
pub unsafe fn partition_11(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: Option<unsafe fn(i32) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && ((pred).unwrap()(
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
    )) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(
        it,
        (RandomAccessIterator<i32>),
        |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (pred).unwrap()(
                (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)),
            ) {
                swap(
                    ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)
                        .bind_lvalue(),
                    ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                        as *mut i32)
                        .bind_lvalue(),
                );
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn stable_partition_12(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: Option<unsafe fn(i32) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && ((pred).unwrap()(
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
    )) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(
        it,
        (RandomAccessIterator<i32>),
        |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (pred).unwrap()(
                (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)),
            ) {
                object!(next, (RandomAccessIterator<i32>), |next| {
                    Constructor::construct((next), ((&mut it).bind_lvalue_const(),))
                });
                PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
                {
                    temporary!(__tmp_109: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_110: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_111: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        ({
                            temporary!(
                                __tmp_109,
                                Constructor::construct(
                                    (&raw mut __tmp_109),
                                    ((first).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_110,
                                Constructor::construct(
                                    (&raw mut __tmp_110),
                                    ((&mut it).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_111,
                                Constructor::construct(
                                    (&raw mut __tmp_111),
                                    ((&mut next).bind_lvalue_const(),)
                                )
                            );
                            rotate_10(
                                &raw mut __v,
                                ParameterObject::bind(&mut __tmp_109),
                                ParameterObject::bind(&mut __tmp_110),
                                ParameterObject::bind(&mut __tmp_111),
                            )
                        });
                    }
                };
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_until_56(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)))
            {
                Constructor::construct((__return), ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_46(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    return {
        temporary!(__tmp_113: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_114: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_112: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_112,
                ({
                    temporary!(
                        __tmp_113,
                        Constructor::construct(
                            (&raw mut __tmp_113),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_114,
                        Constructor::construct((&raw mut __tmp_114), ((last).bind_lvalue_const(),))
                    );
                    is_sorted_until_56(
                        &raw mut __tmp_112,
                        ParameterObject::bind(&mut __tmp_113),
                        ParameterObject::bind(&mut __tmp_114),
                    )
                })
            ))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn lower_bound_57(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    let mut n: isize = {
        temporary!(__tmp_115: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_116: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_115,
                Constructor::construct((&raw mut __tmp_115), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_116,
                Constructor::construct((&raw mut __tmp_116), ((last).bind_lvalue_const(),))
            );
            distance_40(
                ParameterObject::bind(&mut __tmp_115),
                ParameterObject::bind(&mut __tmp_116),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<i32>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_52(LvalueRef::bind(&mut middle), (half as i64));
        if ((*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr() as *mut i32))
            < (*value))
        {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn upper_bound_58(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    let mut n: isize = {
        temporary!(__tmp_117: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_118: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_117,
                Constructor::construct((&raw mut __tmp_117), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_118,
                Constructor::construct((&raw mut __tmp_118), ((last).bind_lvalue_const(),))
            );
            distance_40(
                ParameterObject::bind(&mut __tmp_117),
                ParameterObject::bind(&mut __tmp_118),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<i32>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_52(LvalueRef::bind(&mut middle), (half as i64));
        if ((*value)
            < (*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut i32)))
        {
            n = half;
        } else {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn equal_range_39(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    __return.write({
        temporary!(__tmp_119: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_120: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_121: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_122: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (
            ({
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_119,
                        Constructor::construct(
                            (&raw mut __tmp_119),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_120,
                        Constructor::construct((&raw mut __tmp_120), ((last).bind_lvalue_const(),))
                    );
                    lower_bound_57(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_119),
                        ParameterObject::bind(&mut __tmp_120),
                        LvalueRef::bind(value),
                    )
                });
                __v
            }),
            ({
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_121,
                        Constructor::construct(
                            (&raw mut __tmp_121),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_122,
                        Constructor::construct((&raw mut __tmp_122), ((last).bind_lvalue_const(),))
                    );
                    upper_bound_58(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_121),
                        ParameterObject::bind(&mut __tmp_122),
                        LvalueRef::bind(value),
                    )
                });
                __v
            }),
        )
    });
    return;
}
pub unsafe fn binary_search_38(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_123: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_124: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_123,
                Constructor::construct((&raw mut __tmp_123), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_124,
                Constructor::construct((&raw mut __tmp_124), ((last).bind_lvalue_const(),))
            );
            lower_bound_57(
                it,
                ParameterObject::bind(&mut __tmp_123),
                ParameterObject::bind(&mut __tmp_124),
                LvalueRef::bind(value),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!((*value)
        < (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))));
}
pub unsafe fn merge_19(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            (first1).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        )) && ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
            as *mut i32))
            < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first2 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(&raw mut out),
        );
    }
    return out;
}
pub unsafe fn set_union_17(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            (first1).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        )) && ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
            as *mut i32))
            < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first2 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        } else {
            if (NotEqualComparable::is_not_equal(
                (first2).bind_lvalue_const(),
                (last2).bind_lvalue_const(),
            )) && (!((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i32))))
            {
                PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(&raw mut out),
        );
    }
    return out;
}
pub unsafe fn set_intersection_18(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        if ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))
            < (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32)))
        {
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        } else if ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
            as *mut i32))
            < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32)))
        {
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
    }
    return out;
}
pub unsafe fn push_heap_14(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if !((*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr()))
        {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn sift_down_59(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ((*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
                < (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr()))
        {
            child.prefix_inc();
        }
        if !((*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr()))
        {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn sift_down_60(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ({
                let _o: *const P = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                P::operator_lt(
                    LvalueRef::bind(
                        &raw const (*Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(child as isize)).bind_lvalue_const(),
                        )
                        .as_ptr()),
                    ),
                    LvalueRef::bind(_o),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            let _o: *const P = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            P::operator_lt(
                LvalueRef::bind(
                    &raw const (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(parent as isize)).bind_lvalue_const(),
                    )
                    .as_ptr()),
                ),
                LvalueRef::bind(_o),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn pop_heap_15(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_125: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_125,
                    Constructor::construct((&raw mut __tmp_125), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_59(ParameterObject::bind(&mut __tmp_125), _parent, _n)
            })
        };
    }
}
pub unsafe fn pop_heap_61(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_126: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_126,
                    Constructor::construct((&raw mut __tmp_126), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_60(ParameterObject::bind(&mut __tmp_126), _parent, _n)
            })
        };
    }
}
pub unsafe fn make_heap_13(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = ((n) / (2_isize));
        'loop_: while ((i) > (0_isize)) {
            i.prefix_dec();
            {
                temporary!(__tmp_127: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_127,
                        Constructor::construct(
                            (&raw mut __tmp_127),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    sift_down_59(
                        ParameterObject::bind(&mut __tmp_127),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub unsafe fn make_heap_62(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = ((n) / (2_isize));
        'loop_: while ((i) > (0_isize)) {
            i.prefix_dec();
            {
                temporary!(__tmp_128: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_128,
                        Constructor::construct(
                            (&raw mut __tmp_128),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    sift_down_60(
                        ParameterObject::bind(&mut __tmp_128),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub unsafe fn sort_heap_16(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize))
    {
        'for_body: {
            {
                temporary!(__tmp_129: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_130: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_129,
                        Constructor::construct(
                            (&raw mut __tmp_129),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_130,
                        Constructor::construct((&raw mut __tmp_130), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_15(
                        ParameterObject::bind(&mut __tmp_129),
                        ParameterObject::bind(&mut __tmp_130),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_heap_63(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize))
    {
        'for_body: {
            {
                temporary!(__tmp_131: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                temporary!(__tmp_132: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_131,
                        Constructor::construct(
                            (&raw mut __tmp_131),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_132,
                        Constructor::construct((&raw mut __tmp_132), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_61(
                        ParameterObject::bind(&mut __tmp_131),
                        ParameterObject::bind(&mut __tmp_132),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_22(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    {
        temporary!(__tmp_133: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_134: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_133,
                Constructor::construct((&raw mut __tmp_133), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_134,
                Constructor::construct((&raw mut __tmp_134), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (comp.copy_from())).bind_parameter_object(),
        )
    };
}
pub unsafe fn partial_sort_24(
    first: ParameterObject<RandomAccessIterator<P>>,
    middle: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let middle = (middle.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    {
        temporary!(__tmp_135: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_136: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_135,
                Constructor::construct((&raw mut __tmp_135), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_136,
                Constructor::construct((&raw mut __tmp_136), ((middle).bind_lvalue_const(),))
            );
            make_heap_62(
                ParameterObject::bind(&mut __tmp_135),
                ParameterObject::bind(&mut __tmp_136),
            )
        })
    };
    {
        object!(it, (RandomAccessIterator<P>), |it| Constructor::construct(
            (it),
            ((middle).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    let _o: *const P = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut P));
                    P::operator_lt(
                        LvalueRef::bind(
                            &raw const (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                .as_ptr() as *mut P)),
                        ),
                        LvalueRef::bind(_o),
                    )
                }) {
                    swap(
                        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut P)
                            .bind_lvalue(),
                        ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P)
                            .bind_lvalue(),
                    );
                    {
                        temporary!(__tmp_137: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                        ({
                            temporary!(
                                __tmp_137,
                                Constructor::construct(
                                    (&raw mut __tmp_137),
                                    ((first).bind_lvalue_const(),)
                                )
                            );
                            let _parent: i64 = (({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (middle).bind_lvalue_const(),
                                );
                                __r
                            }) as i64);
                            let _n: i64 = (({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (first).bind_lvalue_const(),
                                );
                                __r
                            }) as i64);
                            sift_down_60(ParameterObject::bind(&mut __tmp_137), _parent, _n)
                        })
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_138: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_139: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_138,
                Constructor::construct((&raw mut __tmp_138), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_139,
                Constructor::construct((&raw mut __tmp_139), ((middle).bind_lvalue_const(),))
            );
            sort_heap_63(
                ParameterObject::bind(&mut __tmp_138),
                ParameterObject::bind(&mut __tmp_139),
            )
        })
    };
}
pub unsafe fn nth_element_47(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let nth = (nth.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_140: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_141: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_140,
                Constructor::construct((&raw mut __tmp_140), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_141,
                Constructor::construct((&raw mut __tmp_141), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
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
}
pub unsafe fn min_30(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
    let mut result: *const i32 = (*list).begin();
    {
        let mut it: *const i32 = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if ((*it) < (*result)) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    return (*result);
}
pub unsafe fn max_31(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
    let mut result: *const i32 = (*list).begin();
    {
        let mut it: *const i32 = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if ((*result) < (*it)) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    return (*result);
}
pub unsafe fn clamp_32(
    value: LvalueRef<Const<i32>>,
    low: LvalueRef<Const<i32>>,
    high: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let value = (value.as_ptr() as *const i32);
    let low = (low.as_ptr() as *const i32);
    let high = (high.as_ptr() as *const i32);
    return LvalueRef::bind(if ((*value) < (*low)) {
        (low)
    } else {
        (if ((*high) < (*value)) {
            (high)
        } else {
            (value)
        })
    });
}
pub unsafe fn minmax_element_35(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    object!(low, (RandomAccessIterator<i32>), |low| {
        Constructor::construct((low), ((first).bind_lvalue_const(),))
    });
    object!(high, (RandomAccessIterator<i32>), |high| {
        Constructor::construct((high), ((first).bind_lvalue_const(),))
    });
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    __return.write((((low).clone()), ((high).clone())));
    return;
}
pub unsafe fn lexicographical_compare_49(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                (first1).bind_lvalue_const(),
                (last1).bind_lvalue_const(),
            )) || ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return true;
            }
            if ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return false;
}
pub unsafe fn next_permutation_21(mut first: *mut i32, mut last: *mut i32) -> bool {
    if ((first) == (last)) {
        return false;
    }
    let mut i: *mut i32 = last;
    i.prefix_dec();
    'loop_: while ((i) != (first)) {
        let mut next: *mut i32 = i;
        i.prefix_dec();
        if ((*i) < (*next)) {
            let mut j: *mut i32 = last;
            j.prefix_dec();
            'loop_: while !((*i) < (*j)) {
                j.prefix_dec();
            }
            swap((i).bind_lvalue(), (j).bind_lvalue());
            reverse_55(next, last);
            return true;
        }
    }
    reverse_55(first, last);
    return false;
}
pub unsafe fn accumulate_29(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op: FnPtr<
        fn(*mut Vec<libc::c_char>, ParameterObject<Vec<libc::c_char>>, LvalueRef<Const<P>>),
    >,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_143: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_142: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_142,
                            ({
                                temporary!(__tmp_143 = std::mem::replace((&mut (*init)), vec![0]));
                                op.call(
                                    &raw mut __tmp_142,
                                    ParameterObject::bind(&mut __tmp_143),
                                    LvalueRef::bind(
                                        &(*((Indirection::indirection((first).bind_lvalue_const()))
                                            .as_ptr()
                                            as *mut P)),
                                    ),
                                )
                            })
                        )))),
                        vec![0],
                    );
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace((&mut (*init)), vec![0]));
    return;
}
pub unsafe fn inner_product_36(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) -> i32 {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            init = ((init)
                + ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    * (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                        as *mut i32))));
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn partial_sum_45(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = ((sum)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn gcd_33(mut m: i32, mut n: i32) -> i32 {
    let mut a: i32 = if ((m) < (0)) { -(m as i32) } else { (m as i32) };
    let mut b: i32 = if ((n) < (0)) { -(n as i32) } else { (n as i32) };
    'loop_: while ((b) != (0)) {
        let mut rest: i32 = ((a) % (b));
        a = b;
        b = rest;
    }
    return a;
}
pub unsafe fn lcm_34(mut m: i32, mut n: i32) -> i32 {
    if ((m) == (0)) || ((n) == (0)) {
        return 0;
    }
    let mut a: i32 = if ((m) < (0)) { -(m as i32) } else { (m as i32) };
    let mut b: i32 = if ((n) < (0)) { -(n as i32) } else { (n as i32) };
    return (((a) / (gcd_33(a, b))) * (b));
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        P::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
