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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false__
{
    base_:
        std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false__ { type DifferenceType = isize ; type ValueType = (table29_member_operator_Version, i32) ; type Pointer = *mut (table29_member_operator_Version, i32) ; type Reference = LvalueRef<(table29_member_operator_Version, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true__ { type DifferenceType = isize ; type ValueType = (table29_member_operator_Version, i32) ; type Pointer = *const (table29_member_operator_Version, i32) ; type Reference = LvalueRef<Const<(table29_member_operator_Version, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_table29_member_operator_Version_ {
    __empty: u8,
}
impl std_less_table29_member_operator_Version_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<table29_member_operator_Version>>,
        b: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_table29_member_operator_Version_);
        let a = (a.as_ptr() as *const table29_member_operator_Version);
        let b = (b.as_ptr() as *const table29_member_operator_Version);
        return table29_member_operator_Version::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_table29_member_operator_Version__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_table29_member_operator_Version__int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(table29_member_operator_Version, i32)>>,
    ) -> LvalueRef<Const<table29_member_operator_Version>> {
        let value = (value.as_ptr() as *const (table29_member_operator_Version, i32));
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__
{
    pub __node_:
        *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int____std_pair_const_table29_member_operator_Version__int__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(table29_member_operator_Version, i32)>>,
    ) {
        let args = (args.as_ptr() as *const (table29_member_operator_Version, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<table29_member_operator_Version>>,
    ) {
        let key = (key.as_ptr() as *const table29_member_operator_Version);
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
pub struct std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (table29_member_operator_Version, i32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_0(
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
pub unsafe fn __cpp2rust_tree_previous_1(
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
pub unsafe fn __cpp2rust_tree_replace_2(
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
pub unsafe fn __cpp2rust_tree_rotate_left_3(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_2(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_4(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_2(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_5(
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
                __cpp2rust_tree_rotate_left_3(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_4(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_4(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_3(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(table29_member_operator_Version, i32)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ );
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut (table29_member_operator_Version, i32) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__))
            .value as *mut (table29_member_operator_Version, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_,
    > {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ );
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    type DifferenceType = isize;
    type ValueType = (table29_member_operator_Version, i32);
    type Pointer = *mut (table29_member_operator_Version, i32);
    type Reference = LvalueRef<(table29_member_operator_Version, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { __link_ : std::ptr::null_mut() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___true_
{
    type DifferenceType = isize;
    type ValueType = (table29_member_operator_Version, i32);
    type Pointer = *const (table29_member_operator_Version, i32);
    type Reference = LvalueRef<Const<(table29_member_operator_Version, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_table29_member_operator_Version_,
}
impl std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_table29_member_operator_Version_ >::default() ); std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); let key = (key.as_ptr() as *const table29_member_operator_Version ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __lower_bound_71_struct_table29_member_operator_Version ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<table29_member_operator_Version >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_table29_member_operator_Version__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ ) ) . value ) , ) ).as_ptr() as *const table29_member_operator_Version ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); let key = (key.as_ptr() as *const table29_member_operator_Version ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const table29_member_operator_Version ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const table29_member_operator_Version ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_table29_member_operator_Version__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const table29_member_operator_Version ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const table29_member_operator_Version ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_struct_table29_member_operator_Version ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); let key = (key.as_ptr() as *const table29_member_operator_Version ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_table29_member_operator_Version_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const table29_member_operator_Version ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ >, ) -> LvalueRef<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_table29_member_operator_Version__int__value_compare {
    compare_: std_less_table29_member_operator_Version_,
}
impl std_map_table29_member_operator_Version__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ { pub __base : std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ , }
impl Upcast<std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_> for std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ { unsafe fn upcast(__p: *mut std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ ) -> *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ) } }
impl Downcast<std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___> for std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ ) -> *mut std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___  { (derived_ptr!(__p, std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___, __base) as *mut std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ ) } }
impl std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<table29_member_operator_Version >>, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ ); let key = (key.as_ptr() as *const table29_member_operator_Version ); return LvalueRef ::bind ( { temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_0, std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ ); std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ ); std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_, bool) , key: LvalueRef<Const<table29_member_operator_Version >>, ) { let this = (this.as_ptr() as *mut std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ ); let key = (key.as_ptr() as *const table29_member_operator_Version ); std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: __try_emplace_12_const_struct_table29_member_operator_Version_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_struct_table29_member_operator_Version_ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_, bool) , key: LvalueRef<Const<table29_member_operator_Version >>, ) { let this = (this.as_ptr() as *mut std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ ); let key = (key.as_ptr() as *const table29_member_operator_Version ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_table29_member_operator_Version__int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_equal_operator_Ticket {
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let this = (this.as_ptr() as *const table28_equal_operator_Ticket);
        let other = (other.as_ptr() as *const table28_equal_operator_Ticket);
        return (((*this).number) == ((*other).number));
    }
}
pub unsafe fn test_6() {
    object!(
        tickets,
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| Constructor::construct(
            (tickets),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ]) as *const table28_equal_operator_Ticket),
                5
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_3: table28_equal_operator_Ticket = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(
                    __tmp_1,
                    match (
                        (temporary!(__tmp_3 = table28_equal_operator_Ticket { number: 7 })
                            as *const table28_equal_operator_Ticket),
                    ) {
                        (__tmp_2,) => {
                            {
                                let __it = (temporary!(__tmp_4 = (tickets).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_5 = (tickets).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_2)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_1), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .number)
                == (7))
        )
    };
    {
        temporary!(__tmp_8: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_6,
                    match ((&mut (table28_equal_operator_Ticket { number: 5 })
                        as *const table28_equal_operator_Ticket),)
                    {
                        (__tmp_7,) => {
                            {
                                let __it = (temporary!(__tmp_8 = (tickets).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_9 = (tickets).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_7)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_6), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut ((tickets).end())).bind_lvalue_const()
            ))
        )
    };
    object!(
        last,
        (RandomAccessIterator<table28_equal_operator_Ticket>),
        |last| {
            temporary!(__tmp_10: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
            {
                let __it = (temporary!(__tmp_10 = (tickets).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_11 = (tickets).end()))
                    .bind_parameter_object()
                    .as_ptr();
                if Cpp17EqualityComparable::is_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    Constructor::construct((last), (__last.bind_rvalue(),));
                } else {
                    Constructor::construct((last), (__it.bind_lvalue_const(),));
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        if !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((last).bind_lvalue_const()),
                            Indirection::indirection(__it.bind_lvalue_const()),
                        ) {
                            PrefixIncrement::prefix_increment((last).bind_lvalue());
                            <table28_equal_operator_Ticket as AssignableFrom<_>>::assign_from(
                                Indirection::indirection((last).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            );
                        }
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    PrefixIncrement::prefix_increment((last).bind_lvalue());
                }
            }
        }
    );
    assert!(
        ((((*(tickets).element((0_usize))).number) == (4))
            && (((*(tickets).element((1_usize))).number) == (7))
            && (((*(tickets).element((2_usize))).number) == (9)))
    );
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue()).as_ptr();
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut last).bind_lvalue_const(),
            (&mut ((tickets).end())).bind_lvalue_const()
        ))
    );
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue()).as_ptr();
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut last).bind_lvalue_const(),
            (&mut ((tickets).end())).bind_lvalue_const()
        ))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Ticket {
    pub number: i32,
}
impl table28_result_convertible_to_bool_Ticket {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = (this.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        let other = (other.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).number) == ((*other).number)),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Badge {
    pub id: i32,
}
impl table28_result_convertible_to_bool_Badge {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<i32>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = (this.as_ptr() as *const table28_result_convertible_to_bool_Badge);
        let other = (other.as_ptr() as *const i32);
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).id) == (*other)),
        };
    }
}
pub unsafe fn test_7() {
    object!(
        tickets,
        (CxxVector<table28_result_convertible_to_bool_Ticket>),
        |tickets| Constructor::construct(
            (tickets),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ]) as *const table28_result_convertible_to_bool_Ticket),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_14: table28_result_convertible_to_bool_Ticket = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(
                    __tmp_12,
                    match ((temporary!(
                        __tmp_14 = table28_result_convertible_to_bool_Ticket { number: 9 }
                    )
                        as *const table28_result_convertible_to_bool_Ticket),)
                    {
                        (__tmp_13,) => {
                            {
                                let __it = (temporary!(__tmp_15 = (tickets).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_16 = (tickets).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_13)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_12), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .number)
                == (9))
        )
    };
    {
        temporary!(__tmp_19: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_17,
                    match (
                        (&mut (table28_result_convertible_to_bool_Ticket { number: 5 })
                            as *const table28_result_convertible_to_bool_Ticket),
                    ) {
                        (__tmp_18,) => {
                            {
                                let __it = (temporary!(__tmp_19 = (tickets).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_20 = (tickets).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_18)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_17), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut ((tickets).end())).bind_lvalue_const()
            ))
        )
    };
    object!(
        badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| Constructor::construct(
            (badges),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ]) as *const table28_result_convertible_to_bool_Badge),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(
                    __tmp_21,
                    match ((temporary!(__tmp_23 = 2) as *const i32),) {
                        (__tmp_22,) => {
                            {
                                let __it = (temporary!(__tmp_24 = (badges).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_25 = (badges).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_22)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_21), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .id) == (2))
        )
    };
    {
        temporary!(__tmp_28: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_26,
                    match ((&mut (8) as *const i32),) {
                        (__tmp_27,) => {
                            {
                                let __it = (temporary!(__tmp_28 = (badges).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_29 = (badges).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_27)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_26), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut ((badges).end())).bind_lvalue_const()
            ))
        )
    };
}
pub static mut less_calls_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_member_operator_Version {
    pub major: i32,
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let this = (this.as_ptr() as *const table29_member_operator_Version);
        let other = (other.as_ptr() as *const table29_member_operator_Version);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_8)).prefix_inc();
        return (((*this).major) < ((*other).major))
            || ((((*this).major) == ((*other).major)) && (((*this).minor) < ((*other).minor)));
    }
}
pub unsafe fn test_9() {
    let mut old_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 1, minor: 4 };
    let mut new_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 2, minor: 0 };
    assert!(
        (((*{
            let __a: *const _ = (&mut old_version);
            let __b: *const _ = (&mut new_version);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (2))
    );
    assert!(
        (((*{
            let __a: *const _ = (&mut old_version);
            let __b: *const _ = (&mut new_version);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_8)) == (2)));
    object!(
        versions,
        (CxxVector<table29_member_operator_Version>),
        |versions| Constructor::construct(
            (versions),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ]) as *const table29_member_operator_Version),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_30: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_30 = (versions).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_31 = (versions).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut table29_member_operator_Version {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const table29_member_operator_Version;
                let __b = __at(__y) as *const table29_member_operator_Version;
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
    assert!(
        ((((*(versions).element((0_usize))).major) == (1))
            && (((*(versions).element((0_usize))).minor) == (9)))
    );
    assert!(
        ((((*(versions).element((1_usize))).major) == (2))
            && (((*(versions).element((1_usize))).minor) == (0)))
    );
    assert!(
        ((((*(versions).element((2_usize))).major) == (2))
            && (((*(versions).element((2_usize))).minor) == (1)))
    );
    {
        temporary!(__tmp_33: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_32, {
                    let __it = (temporary!(__tmp_33 = (versions).begin()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_34 = (versions).end()))
                        .bind_parameter_object()
                        .as_ptr();
                    Constructor::construct((&raw mut __tmp_32), (__it.bind_lvalue_const(),));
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
                                Indirection::indirection((&raw mut __tmp_32).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    (&raw mut __tmp_32).bind_lvalue(),
                                    __it.bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                    }
                }))
                .bind_lvalue_const()
            )
            .as_ptr())
            .minor)
                == (1))
        )
    };
    object!(downloads, std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___::constructor_1());
    ( * ((std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut downloads ) , LvalueRef ::bind ( & new_version ) , ) ).as_ptr() as *mut i32 ) ) = 7 ;
    ( * ((std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut downloads ) , LvalueRef ::bind ( & old_version ) , ) ).as_ptr() as *mut i32 ) ) = 3 ;
    ( * ((std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut downloads ) , LvalueRef ::bind ( & new_version ) , ) ).as_ptr() as *mut i32 ) ) += 1 ;
    assert!((( ( std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: size ( LvalueRef::bind(&raw const downloads . __base ) , ) ) == ( 2_usize ) ) ));
    {
        temporary!(__tmp_35: std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ = ZeroInitialization::zero_init());
        assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_35 = std___cpp2rust_tree_table29_member_operator_Version__std_pair_const_table29_member_operator_Version__int___std___cpp2rust_key_of_map_table29_member_operator_Version__int___std_less_table29_member_operator_Version___true_ :: begin_13 ( LvalueRef::bind(&raw mut downloads . __base ) , ) ) ) ) ) , ) ) ).1 ) == ( 3 ) ) ))
    };
    assert!((( ( ( * ((std_map_table29_member_operator_Version__int__std_less_table29_member_operator_Version___std_allocator_std_pair_const_table29_member_operator_Version__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut downloads ) , LvalueRef ::bind ( & new_version ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 8 ) ) ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Weight {
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        mut other: table29_other_operator_shapes_Weight,
    ) -> bool {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Weight);
        return (((*this).grams) < (other.grams));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Height {
    pub millimeters: i32,
}
pub unsafe fn operator_lt_10(
    lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
) -> bool {
    let lhs = (lhs.as_ptr() as *const table29_other_operator_shapes_Height);
    let rhs = (rhs.as_ptr() as *const table29_other_operator_shapes_Height);
    return (((*lhs).millimeters) < ((*rhs).millimeters));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Depth {
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Depth);
        let other = (other.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).millimeters),
            &((*other).millimeters),
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Length {
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Length);
        let _a0 = (_a0.as_ptr() as *const table29_other_operator_shapes_Length);
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).meters), &((*_a0).meters)),
            );
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Length);
        let _a0 = (_a0.as_ptr() as *const table29_other_operator_shapes_Length);
        return (((*this).meters) == ((*_a0).meters));
    }
}
pub unsafe fn test_11() {
    {
        temporary!(__tmp_36: table29_other_operator_shapes_Weight = ZeroInitialization::zero_init());
        temporary!(__tmp_37: table29_other_operator_shapes_Weight = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_36 = table29_other_operator_shapes_Weight { grams: 3 });
                temporary!(__tmp_37 = table29_other_operator_shapes_Weight { grams: 5 });
                (*{
                    let __a: *const _ = (&mut __tmp_36);
                    let __b: *const _ = (&mut __tmp_37);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .grams
            }) == (5))
        )
    };
    {
        temporary!(__tmp_38: table29_other_operator_shapes_Height = ZeroInitialization::zero_init());
        temporary!(__tmp_39: table29_other_operator_shapes_Height = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_38 = table29_other_operator_shapes_Height { millimeters: 30 });
                temporary!(__tmp_39 = table29_other_operator_shapes_Height { millimeters: 50 });
                (*{
                    let __a: *const _ = (&mut __tmp_38);
                    let __b: *const _ = (&mut __tmp_39);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .millimeters
            }) == (30))
        )
    };
    {
        temporary!(__tmp_40: table29_other_operator_shapes_Depth = ZeroInitialization::zero_init());
        temporary!(__tmp_41: table29_other_operator_shapes_Depth = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_40 = table29_other_operator_shapes_Depth { millimeters: 7 });
                temporary!(__tmp_41 = table29_other_operator_shapes_Depth { millimeters: 4 });
                (*{
                    let __a: *const _ = (&mut __tmp_40);
                    let __b: *const _ = (&mut __tmp_41);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .millimeters
            }) == (7))
        )
    };
    {
        temporary!(__tmp_42: table29_other_operator_shapes_Length = ZeroInitialization::zero_init());
        temporary!(__tmp_43: table29_other_operator_shapes_Length = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_42 = table29_other_operator_shapes_Length { meters: 2 });
                temporary!(__tmp_43 = table29_other_operator_shapes_Length { meters: 9 });
                (*{
                    let __a: *const _ = (&mut __tmp_42);
                    let __b: *const _ = (&mut __tmp_43);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .meters
            }) == (2))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Priority {
    pub level: i32,
}
impl table29_result_convertible_to_bool_Priority {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> table29_result_convertible_to_bool_Truth {
        let this = (this.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        let other = (other.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        return table29_result_convertible_to_bool_Truth {
            value: (((*this).level) < ((*other).level)),
        };
    }
}
pub unsafe fn test_12() {
    {
        temporary!(__tmp_44: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        temporary!(__tmp_45: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_44 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_45 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*{
                    let __a: *const _ = (&mut __tmp_44);
                    let __b: *const _ = (&mut __tmp_45);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .level
            }) == (6))
        )
    };
    {
        temporary!(__tmp_46: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        temporary!(__tmp_47: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_46 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_47 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*{
                    let __a: *const _ = (&mut __tmp_46);
                    let __b: *const _ = (&mut __tmp_47);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .level
            }) == (2))
        )
    };
    object!(
        priorities,
        (CxxVector<table29_result_convertible_to_bool_Priority>),
        |priorities| Constructor::construct(
            (priorities),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ]) as *const table29_result_convertible_to_bool_Priority),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_48: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_48 = (priorities).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_49 = (priorities).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut table29_result_convertible_to_bool_Priority {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const table29_result_convertible_to_bool_Priority;
                let __b = __at(__y) as *const table29_result_convertible_to_bool_Priority;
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
    assert!((((*(priorities).element((0_usize))).level) == (1)));
    assert!((((*(priorities).element((1_usize))).level) == (3)));
    assert!((((*(priorities).element((2_usize))).level) == (5)));
    {
        temporary!(__tmp_51: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_50, {
                    let __it = (temporary!(__tmp_51 = (priorities).begin()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_52 = (priorities).end()))
                        .bind_parameter_object()
                        .as_ptr();
                    Constructor::construct((&raw mut __tmp_50), (__it.bind_lvalue_const(),));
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
                                Indirection::indirection((&raw mut __tmp_50).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    (&raw mut __tmp_50).bind_lvalue(),
                                    __it.bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                    }
                }))
                .bind_lvalue_const()
            )
            .as_ptr())
            .level)
                == (5))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let this = (this.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let other = (other.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        return (((*this).value) < ((*other).value));
    }
}
pub unsafe fn test_13() {
    let mut low: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 1 }), (9));
    let mut high: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), (0));
    let mut high_later: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), (5));
    assert!(
        (LessThanComparable::is_less(
            (&mut low).bind_lvalue_const(),
            (&mut high).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut high_later).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (&mut low).bind_lvalue_const(),
            (&mut high_later).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut low).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (&mut high_later).bind_lvalue_const(),
            (&mut high).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut low).bind_lvalue_const()
        )))
    );
    assert!(
        (((*{
            let __a: *const _ = (&mut low);
            let __b: *const _ = (&mut high);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .1) == (0))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_6();
    test_7();
    test_9();
    test_11();
    test_12();
    test_13();
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl AssignableFrom<LvalueRef<Self>> for table28_equal_operator_Ticket {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = (lhs.as_ptr() as *mut Self);
        let rhs = (rhs.as_ptr() as *mut Self);
        LvalueRef::bind({
            (*lhs) = (*rhs);
            lhs
        })
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_result_convertible_to_bool_Ticket
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    unsafe fn equal(
        __return: *mut table28_result_convertible_to_bool_Truth,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Cpp17EqualityComparable<i32, LvalueRef<Self>, LvalueRef<Const<i32>>>
    for table28_result_convertible_to_bool_Badge
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    unsafe fn equal(
        __return: *mut table28_result_convertible_to_bool_Truth,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<i32>>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const i32);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_member_operator_Version
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_member_operator_Version
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Weight
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(LvalueRef::bind(&raw const (*a)), (*b)));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Height
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _lhs: *const Self = a;
                operator_lt_10(LvalueRef::bind(_lhs), LvalueRef::bind(b))
            }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Depth
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Length
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    unsafe fn less(
        __return: *mut table29_result_convertible_to_bool_Truth,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    unsafe fn less(
        __return: *mut table29_result_convertible_to_bool_Truth,
        a: LvalueRef<Self>,
        b: LvalueRef<Self>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for pairs_spec_p3_members_order_pairs_Rank
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    type IndirectionResult = LvalueRef<(table29_member_operator_Version, i32)>;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(table29_member_operator_Version, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (table29_member_operator_Version, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_member_operator_Version {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl ConvertibleTo<bool> for table28_result_convertible_to_bool_Truth {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write(Self::to_bool(LvalueRef::bind(&raw const (*from))));
    }
}
impl ConvertibleTo<bool> for table29_result_convertible_to_bool_Truth {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write(Self::to_bool(LvalueRef::bind(&raw const (*from))));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_member_operator_Version {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_equal_operator_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Badge {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_result_convertible_to_bool_Priority {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_table29_member_operator_Version__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_equal_operator_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Badge {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_result_convertible_to_bool_Priority {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const less_calls_8);
}
