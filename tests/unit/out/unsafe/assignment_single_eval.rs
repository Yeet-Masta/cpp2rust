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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *mut (i32, u32);
    type Reference = LvalueRef<(i32, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *const (i32, u32);
    type Reference = LvalueRef<Const<(i32, u32)>>;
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
pub struct std___cpp2rust_key_of_map_int__unsigned_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__unsigned_int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, u32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, u32));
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, u32)>>) {
        let args = (args.as_ptr() as *const (i32, u32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_u32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, u32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__)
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, u32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, u32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__))
            .value as *mut (i32, u32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *mut (i32, u32);
    type Reference = LvalueRef<(i32, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *const (i32, u32);
    type Reference = LvalueRef<Const<(i32, u32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_int__unsigned_int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__unsigned_int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_> for std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ { unsafe fn upcast(__p: *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ) } }
impl Downcast<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___> for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ) -> *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___  { (derived_ptr!(__p, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___, __base) as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ ) } }
impl std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<u32> {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_0, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
pub unsafe fn test_6() {
    let mut a: [u32; 3] = [10_u32, 20_u32, 30_u32];
    let mut i: i32 = 0;
    match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_1, __tmp_2) => {
            (*__tmp_2) = (*__tmp_2).wrapping_add(__tmp_1);
        }
    };
    libc::printf(
        c"void %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    i = 0;
    let mut sum: u32 = (match ({ 2_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_3, __tmp_4) => {
            (*__tmp_4) = (*__tmp_4).wrapping_add(__tmp_3);
            (*__tmp_4)
        }
    });
    libc::printf(
        c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    i = 0;
    let mut assigned: u32 = (match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_5, __tmp_6) => {
            (*__tmp_6) = __tmp_5;
            (*__tmp_6)
        }
    });
    libc::printf(
        c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    let mut plain: u32 = 10_u32;
    plain = (plain).wrapping_add(5_u32);
    let mut plain_result: u32 = ({
        plain = (plain).wrapping_add(2_u32);
        plain
    });
    libc::printf(
        c"plain %d %d\n".as_ptr() as *const libc::c_char,
        (plain_result as i32),
        (plain as i32),
    );
    i = 0;
    {
        let __tmp_7 = {
            i = 1;
            5_u32
        };
        a[(i) as usize] = a[(i) as usize].wrapping_add(__tmp_7)
    };
    libc::printf(
        c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    a[(0) as usize] = 0_u32;
    let mut selected: u32 = (match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_8, __tmp_9) => {
            (*__tmp_9) = (*__tmp_9).wrapping_add(__tmp_8);
            (*__tmp_9)
        }
    });
    libc::printf(
        c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    a[(0) as usize] = 0_u32;
    selected = (match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_10, __tmp_11) => {
            (*__tmp_11) = __tmp_10;
            (*__tmp_11)
        }
    });
    libc::printf(
        c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
}
pub unsafe fn test_7() {
    let mut a: [i16; 3] = [10_i16, 20_i16, 30_i16];
    let mut i: i32 = 0;
    match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_12, __tmp_13) => {
            (*__tmp_13) = (((*__tmp_13) as i32) + __tmp_12) as i16;
        }
    };
    libc::printf(
        c"void %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    i = 0;
    let mut sum: i16 = (match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_14, __tmp_15) => {
            (*__tmp_15) = (((*__tmp_15) as i32) + __tmp_14) as i16;
            (*__tmp_15)
        }
    });
    libc::printf(
        c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    i = 0;
    let mut assigned: i16 = (match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_16, __tmp_17) => {
            (*__tmp_17) = __tmp_16;
            (*__tmp_17)
        }
    });
    libc::printf(
        c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    let mut plain: i16 = 10_i16;
    plain = ((plain as i32) + 5) as i16;
    let mut plain_result: i16 = ({
        plain = ((plain as i32) + 2) as i16;
        plain
    });
    libc::printf(
        c"plain %d %d\n".as_ptr() as *const libc::c_char,
        (plain_result as i32),
        (plain as i32),
    );
    i = 0;
    {
        let __tmp_18 = ({
            i = 1;
            5_i16
        } as i32);
        a[(i) as usize] = ((a[(i) as usize] as i32) + __tmp_18) as i16
    };
    libc::printf(
        c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    a[(0) as usize] = 0_i16;
    let mut selected: i16 = (match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_19, __tmp_20) => {
            (*__tmp_20) = (((*__tmp_20) as i32) + __tmp_19) as i16;
            (*__tmp_20)
        }
    });
    libc::printf(
        c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
    a[(0) as usize] = 0_i16;
    selected = (match ({ 1_i16 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_21, __tmp_22) => {
            (*__tmp_22) = __tmp_21;
            (*__tmp_22)
        }
    });
    libc::printf(
        c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32),
    );
}
pub unsafe fn test_8() {
    let mut a: [i32; 3] = [10, 20, 30];
    let mut i: i32 = 0;
    a[(i.postfix_inc()) as usize] += 5;
    libc::printf(
        c"void %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    i = 0;
    let mut sum: i32 = (match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_23, __tmp_24) => {
            (*__tmp_24) = (*__tmp_24) + __tmp_23;
            (*__tmp_24)
        }
    });
    libc::printf(
        c"compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (sum),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    i = 0;
    let mut assigned: i32 = (match ({ 99 }, &mut (a[(i.postfix_inc()) as usize])) {
        (__tmp_25, __tmp_26) => {
            (*__tmp_26) = __tmp_25;
            (*__tmp_26)
        }
    });
    libc::printf(
        c"simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (assigned),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    let mut plain: i32 = 10;
    plain += 5;
    let mut plain_result: i32 = ({
        plain += 2;
        plain
    });
    libc::printf(
        c"plain %d %d\n".as_ptr() as *const libc::c_char,
        (plain_result),
        (plain),
    );
    i = 0;
    a[(i) as usize] += {
        i = 1;
        5
    };
    libc::printf(
        c"rhs target %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    a[(0) as usize] = 0;
    let mut selected: i32 = (match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_27, __tmp_28) => {
            (*__tmp_28) = (*__tmp_28) + __tmp_27;
            (*__tmp_28)
        }
    });
    libc::printf(
        c"self compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (selected),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    a[(0) as usize] = 0;
    selected = (match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
        (__tmp_29, __tmp_30) => {
            (*__tmp_30) = __tmp_29;
            (*__tmp_30)
        }
    });
    libc::printf(
        c"self simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (selected),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
}
pub unsafe fn test_comma_9() {
    let mut x: u32 = 10_u32;
    let mut i: i32 = 0;
    match (
        { 5_u32 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_31, __tmp_32) => {
            (*__tmp_32) = (*__tmp_32).wrapping_add(__tmp_31);
        }
    };
    libc::printf(
        c"direct void %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (x as i32),
    );
    let mut result: u32 = (match (
        { 2_u32 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_33, __tmp_34) => {
            (*__tmp_34) = (*__tmp_34).wrapping_add(__tmp_33);
            (*__tmp_34)
        }
    });
    libc::printf(
        c"direct compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (x as i32),
    );
    result = (match (
        { 99_u32 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_35, __tmp_36) => {
            (*__tmp_36) = __tmp_35;
            (*__tmp_36)
        }
    });
    libc::printf(
        c"direct simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (x as i32),
    );
    let mut p: *mut u32 = (&mut x as *mut u32);
    match (
        { 5_u32 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_37, __tmp_38) => {
            (*__tmp_38) = (*__tmp_38).wrapping_add(__tmp_37);
        }
    };
    libc::printf(
        c"indirect void %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        ((*p) as i32),
    );
    result = (match (
        { 2_u32 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_39, __tmp_40) => {
            (*__tmp_40) = (*__tmp_40).wrapping_add(__tmp_39);
            (*__tmp_40)
        }
    });
    libc::printf(
        c"indirect compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        ((*p) as i32),
    );
    result = (match (
        { 99_u32 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_41, __tmp_42) => {
            (*__tmp_42) = __tmp_41;
            (*__tmp_42)
        }
    });
    libc::printf(
        c"indirect simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        ((*p) as i32),
    );
}
pub unsafe fn test_comma_10() {
    let mut x: i16 = 10_i16;
    let mut i: i32 = 0;
    match (
        { 5 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_43, __tmp_44) => {
            (*__tmp_44) = (((*__tmp_44) as i32) + __tmp_43) as i16;
        }
    };
    libc::printf(
        c"direct void %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (x as i32),
    );
    let mut result: i16 = (match (
        { 2 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_45, __tmp_46) => {
            (*__tmp_46) = (((*__tmp_46) as i32) + __tmp_45) as i16;
            (*__tmp_46)
        }
    });
    libc::printf(
        c"direct compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (x as i32),
    );
    result = (match (
        { 99_i16 },
        &mut (*({
            i.prefix_inc();
            &mut x
        })),
    ) {
        (__tmp_47, __tmp_48) => {
            (*__tmp_48) = __tmp_47;
            (*__tmp_48)
        }
    });
    libc::printf(
        c"direct simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (x as i32),
    );
    let mut p: *mut i16 = (&mut x as *mut i16);
    match (
        { 5 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_49, __tmp_50) => {
            (*__tmp_50) = (((*__tmp_50) as i32) + __tmp_49) as i16;
        }
    };
    libc::printf(
        c"indirect void %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        ((*p) as i32),
    );
    result = (match (
        { 2 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_51, __tmp_52) => {
            (*__tmp_52) = (((*__tmp_52) as i32) + __tmp_51) as i16;
            (*__tmp_52)
        }
    });
    libc::printf(
        c"indirect compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        ((*p) as i32),
    );
    result = (match (
        { 99_i16 },
        &mut (*({
            i.prefix_inc();
            (p).clone()
        })),
    ) {
        (__tmp_53, __tmp_54) => {
            (*__tmp_54) = __tmp_53;
            (*__tmp_54)
        }
    });
    libc::printf(
        c"indirect simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        ((*p) as i32),
    );
}
pub unsafe fn test_reference_members_11() {
    let mut index: u32 = 0_u32;
    let mut other: u32 = 77_u32;
    let mut a: [Slot_12; 2] = [Slot_12 { value: &mut index }, Slot_12 { value: &mut other }];
    (*a[(index) as usize].value) = (*a[(index) as usize].value).wrapping_add(1_u32);
    libc::printf(
        c"reference void %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
    );
    index = 0_u32;
    let mut result: u32 = (match ({ 1_u32 }, &mut (*a[(index) as usize].value)) {
        (__tmp_55, __tmp_56) => {
            (*__tmp_56) = (*__tmp_56).wrapping_add(__tmp_55);
            (*__tmp_56)
        }
    });
    libc::printf(
        c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_u32;
    result = (match ({ 1_u32 }, &mut (*a[(index) as usize].value)) {
        (__tmp_57, __tmp_58) => {
            (*__tmp_58) = __tmp_57;
            (*__tmp_58)
        }
    });
    libc::printf(
        c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_u32;
    result = (match ({ 1_u32 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
        (__tmp_59, __tmp_60) => {
            (*__tmp_60) = (*__tmp_60).wrapping_add(__tmp_59);
            (*__tmp_60)
        }
    });
    libc::printf(
        c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_u32;
    result = (match (
        {
            {
                index = 1_u32;
                2_u32
            }
        },
        &mut (*a[(index) as usize].value),
    ) {
        (__tmp_61, __tmp_62) => {
            (*__tmp_62) = (*__tmp_62).wrapping_add(__tmp_61);
            (*__tmp_62)
        }
    });
    libc::printf(
        c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_u32;
    (*a[(index) as usize].value) = 1_u32;
    libc::printf(
        c"reference void simple %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
    );
}
pub unsafe fn test_reference_members_13() {
    let mut index: i16 = 0_i16;
    let mut other: i16 = 77_i16;
    let mut a: [Slot_14; 2] = [Slot_14 { value: &mut index }, Slot_14 { value: &mut other }];
    (*a[(index) as usize].value) = (((*a[(index) as usize].value) as i32) + 1) as i16;
    libc::printf(
        c"reference void %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
    );
    index = 0_i16;
    let mut result: i16 = (match ({ 1 }, &mut (*a[(index) as usize].value)) {
        (__tmp_63, __tmp_64) => {
            (*__tmp_64) = (((*__tmp_64) as i32) + __tmp_63) as i16;
            (*__tmp_64)
        }
    });
    libc::printf(
        c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_i16;
    result = (match ({ 1_i16 }, &mut (*a[(index) as usize].value)) {
        (__tmp_65, __tmp_66) => {
            (*__tmp_66) = __tmp_65;
            (*__tmp_66)
        }
    });
    libc::printf(
        c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_i16;
    result = (match ({ 1 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
        (__tmp_67, __tmp_68) => {
            (*__tmp_68) = (((*__tmp_68) as i32) + __tmp_67) as i16;
            (*__tmp_68)
        }
    });
    libc::printf(
        c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_i16;
    result = (match (
        {
            ({
                index = 1_i16;
                2_i16
            } as i32)
        },
        &mut (*a[(index) as usize].value),
    ) {
        (__tmp_69, __tmp_70) => {
            (*__tmp_70) = (((*__tmp_70) as i32) + __tmp_69) as i16;
            (*__tmp_70)
        }
    });
    libc::printf(
        c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
        (result as i32),
    );
    index = 0_i16;
    (*a[(index) as usize].value) = 1_i16;
    libc::printf(
        c"reference void simple %d %d\n".as_ptr() as *const libc::c_char,
        (index as i32),
        (other as i32),
    );
}
pub unsafe fn test_reference_members_15() {
    let mut index: i32 = 0;
    let mut other: i32 = 77;
    let mut a: [Slot_16; 2] = [Slot_16 { value: &mut index }, Slot_16 { value: &mut other }];
    (*a[(index) as usize].value) += 1;
    libc::printf(
        c"reference void %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (other),
    );
    index = 0;
    let mut result: i32 = (match ({ 1 }, &mut (*a[(index) as usize].value)) {
        (__tmp_71, __tmp_72) => {
            (*__tmp_72) = (*__tmp_72) + __tmp_71;
            (*__tmp_72)
        }
    });
    libc::printf(
        c"reference compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (other),
        (result),
    );
    index = 0;
    result = (match ({ 1 }, &mut (*a[(index) as usize].value)) {
        (__tmp_73, __tmp_74) => {
            (*__tmp_74) = __tmp_73;
            (*__tmp_74)
        }
    });
    libc::printf(
        c"reference simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (other),
        (result),
    );
    index = 0;
    result = (match ({ 1 }, &mut (*a[(index.postfix_inc()) as usize].value)) {
        (__tmp_75, __tmp_76) => {
            (*__tmp_76) = (*__tmp_76) + __tmp_75;
            (*__tmp_76)
        }
    });
    libc::printf(
        c"reference effect %d %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (other),
        (result),
    );
    index = 0;
    result = (match (
        {
            {
                index = 1;
                2
            }
        },
        &mut (*a[(index) as usize].value),
    ) {
        (__tmp_77, __tmp_78) => {
            (*__tmp_78) = (*__tmp_78) + __tmp_77;
            (*__tmp_78)
        }
    });
    libc::printf(
        c"reference rhs %d %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (other),
        (result),
    );
    index = 0;
    (*a[(index) as usize].value) = 1;
    libc::printf(
        c"reference void simple %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (other),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_12 {
    pub value: *mut u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_14 {
    pub value: *mut i16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_16 {
    pub value: *mut i32,
}
pub unsafe fn test_pointer_elements_17() {
    let mut index: i32 = 0;
    let mut ptrs: [*mut i32; 2] = [(&mut index as *mut i32), (&mut index as *mut i32)];
    (*ptrs[(index) as usize]) = 1;
    (*ptrs[(index) as usize]) -= 1;
    let mut result: i32 = (match ({ 1 }, &mut (*ptrs[(index) as usize])) {
        (__tmp_79, __tmp_80) => {
            (*__tmp_80) = __tmp_79;
            (*__tmp_80)
        }
    });
    libc::printf(
        c"pointer elements %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (result),
    );
    let mut self_: *mut i32 = (&mut index as *mut i32);
    (*self_.offset(((index) - (1)) as isize)) = 0;
    (*self_.offset((index) as isize)) += 2;
    let mut holder: Holder_18 = Holder_18 {
        p: (&mut index as *mut i32),
    };
    let mut h: *mut Holder_18 = (&mut holder as *mut Holder_18);
    (*(*h).p.offset(((index) - (2)) as isize)) = 3;
    libc::printf(
        c"pointer offsets %d\n".as_ptr() as *const libc::c_char,
        (index),
    );
    (*ptrs[((index) - (3)) as usize]).prefix_inc();
    (*ptrs[((index) - (4)) as usize]).postfix_inc();
    (*self_.offset(((index) - (5)) as isize)).postfix_dec();
    let mut value: i32 = (*(*self_.offset(((index) - (4)) as isize)).prefix_inc());
    libc::printf(
        c"pointer increments %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (value),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_18 {
    pub p: *mut i32,
}
pub unsafe fn test_reference_pointer_19() {
    let mut p: *mut Node_20 = std::ptr::null_mut();
    let mut q: *mut Node_20 = std::ptr::null_mut();
    let mut first: Node_20 = Node_20 { link: &mut p };
    let mut second: Node_20 = Node_20 { link: &mut q };
    p = (&mut first as *mut Node_20);
    q = (&mut first as *mut Node_20);
    let mut result: *mut Node_20 = (match ({ (&mut second as *mut Node_20) }, &mut (*(*p).link)) {
        (__tmp_81, __tmp_82) => {
            (*__tmp_82) = __tmp_81;
            (*__tmp_82).clone()
        }
    });
    libc::printf(
        c"reference pointer %d %d\n".as_ptr() as *const libc::c_char,
        (((p) == (&mut second as *mut Node_20)) as i32),
        (((result) == (&mut second as *mut Node_20)) as i32),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Node_20 {
    pub link: *mut *mut Node_20,
}
pub unsafe fn test_reference_subfields_21() {
    let mut index: Index_22 = Index_22 { value: 0_u32 };
    let mut other: Index_22 = Index_22 { value: 77_u32 };
    let mut a: [Slot_23; 2] = [Slot_23 { ref_: &mut index }, Slot_23 { ref_: &mut other }];
    let mut result: u32 = (match ({ 1_u32 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_83, __tmp_84) => {
            (*__tmp_84) = (*__tmp_84).wrapping_add(__tmp_83);
            (*__tmp_84)
        }
    });
    libc::printf(
        c"reference subfield compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        (index.value as i32),
        (other.value as i32),
    );
    index.value = 0_u32;
    result = (match ({ 1_u32 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_85, __tmp_86) => {
            (*__tmp_86) = __tmp_85;
            (*__tmp_86)
        }
    });
    libc::printf(
        c"reference subfield simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        (index.value as i32),
        (other.value as i32),
    );
}
pub unsafe fn test_reference_subfields_24() {
    let mut index: Index_25 = Index_25 { value: 0_i16 };
    let mut other: Index_25 = Index_25 { value: 77_i16 };
    let mut a: [Slot_26; 2] = [Slot_26 { ref_: &mut index }, Slot_26 { ref_: &mut other }];
    let mut result: i16 = (match ({ 1 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_87, __tmp_88) => {
            (*__tmp_88) = (((*__tmp_88) as i32) + __tmp_87) as i16;
            (*__tmp_88)
        }
    });
    libc::printf(
        c"reference subfield compound %d %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        (index.value as i32),
        (other.value as i32),
    );
    index.value = 0_i16;
    result = (match ({ 1_i16 }, &mut ((*a[(index.value) as usize].ref_).value)) {
        (__tmp_89, __tmp_90) => {
            (*__tmp_90) = __tmp_89;
            (*__tmp_90)
        }
    });
    libc::printf(
        c"reference subfield simple %d %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        (index.value as i32),
        (other.value as i32),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Index_22 {
    pub value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_23 {
    pub ref_: *mut Index_22,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Index_25 {
    pub value: i16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Slot_26 {
    pub ref_: *mut Index_25,
}
pub unsafe fn test_captured_alias_27() {
    let mut x: i16 = 10_i16;
    let mut p: *mut i16 = (&mut x as *mut i16);
    let mut f: FnPtr<fn() -> i16> = lambda!(
        {
            let x: *mut i16 = &mut x;
            let p: *mut *mut i16 = &mut p;
        },
        || -> i16 {
            return ({
                let __tmp_91 = {
                    (*(*p)) = (-1_i32 as i16);
                    0.5_f64
                };
                (*x) = (((*x) as f64) + __tmp_91) as i16;
                (*x)
            });
        }
    );
    let mut result: i32 = (f.call() as i32);
    libc::printf(
        c"captured outer alias %d %d\n".as_ptr() as *const libc::c_char,
        (result),
        (x as i32),
    );
}
pub static mut global_28: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 10 });
pub unsafe fn observe_global_29(mut assigned: i32) -> i32 {
    return ((assigned) + (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28)));
}
pub unsafe fn observe_30(mut assigned: i32, mut stored: *const i32) -> i32 {
    return ((assigned) + (*stored));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct GlobalRecord_Inner {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct GlobalRecord {
    pub inner: GlobalRecord_Inner,
}
pub static mut global_record_31: std::cell::LazyCell<GlobalRecord> =
    std::cell::LazyCell::new(|| unsafe {
        GlobalRecord {
            inner: GlobalRecord_Inner { value: 10 },
        }
    });
pub unsafe fn observe_record_32(mut assigned: i32) -> i32 {
    return ((assigned)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_31))
            .inner
            .value));
}
pub static mut targets_33: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [10, 20] });
pub static mut cursor_34: std::cell::LazyCell<*mut i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut targets_33)).as_mut_ptr()
});
pub unsafe fn test_borrows_35() {
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_global_29({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28)) = 99;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28))
        })),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_global_29({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28)) += 5;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28))
        })),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_global_29({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28)) = observe_30(
                0,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28)) as *mut i32)
                    .cast_const(),
            );
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28))
        })),
    );
    let mut assigned: i32 = (({
        let __tmp_92 = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_36)) = (-1_i32 as i16);
            0.5_f64
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_36)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_36)) as f64) + __tmp_92)
                as i16;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_36))
    }) as i32);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (assigned),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut promoted_36)) as i32),
    );
    let mut aliased: i16 = 10_i16;
    let mut alias: *mut i16 = (&mut aliased as *mut i16);
    assigned = (({
        let __tmp_93 = {
            (*alias) = (-1_i32 as i16);
            0.5_f64
        };
        aliased = ((aliased as f64) + __tmp_93) as i16;
        aliased
    }) as i32);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (assigned),
        (aliased as i32),
    );
    let mut enabled: bool = ({
        let __tmp_94 = {
            observe_30(
                0,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_28)) as *mut i32)
                    .cast_const(),
            );
            0.5_f64
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_37)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut flag_37)) as u8 as f64) + __tmp_94)
                != 0.0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_37))
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (enabled as i32),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut flag_37)) as i32),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (observe_record_32({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_31))
                .inner
                .value = 99;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_record_31))
                .inner
                .value
        })),
    );
    let mut shifted: *mut i32 = ({
        let __tmp_95 = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_34)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut targets_33))
                    .as_mut_ptr()
                    .offset((1) as isize);
            1
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_34)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_34))
                .offset(-(__tmp_95 as isize));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_34))
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_34))
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut targets_33)).as_mut_ptr()))
            as i32),
        (((shifted) == (*std::cell::LazyCell::force_mut(&mut *&raw mut cursor_34))) as i32),
    );
    let mut local: i32 = 10;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                local = 99;
                local
            };
            let _stored: *const i32 = (&mut local as *mut i32).cast_const();
            observe_30(_assigned, _stored)
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                local += 5;
                local
            };
            let _stored: *const i32 = (&mut local as *mut i32).cast_const();
            observe_30(_assigned, _stored)
        }),
    );
    let mut record: Record_38 = Record_38 { value: 10 };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                record.value = 99;
                record.value
            };
            let _stored: *const i32 = (&mut record.value as *mut i32).cast_const();
            observe_30(_assigned, _stored)
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = {
                record.value += 5;
                record.value
            };
            let _stored: *const i32 = (&mut record.value as *mut i32).cast_const();
            observe_30(_assigned, _stored)
        }),
    );
    let mut first: Link_39 = <Link_39>::default();
    first = Link_39 {
        next: (&mut first as *mut Link_39),
    };
    let mut second: Link_39 = Link_39 {
        next: (&mut first as *mut Link_39),
    };
    let selector: *mut *mut Link_39 = &mut first.next;
    let mut selected: *mut Link_39 = (match (
        { (&mut second as *mut Link_39) },
        &mut ((*(*selector)).next),
    ) {
        (__tmp_96, __tmp_97) => {
            (*__tmp_97) = __tmp_96;
            (*__tmp_97).clone()
        }
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((selected) == (&mut second as *mut Link_39)) as i32),
        (((first.next) == (&mut second as *mut Link_39)) as i32),
    );
    object!(values, (CxxVector<i32>), |values| Constructor::construct(
        (values),
        ((1_usize), (&mut (10)).bind_lvalue_const())
    ));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = match ({ 99 }, &mut (*(values).element((0_usize)))) {
                (__tmp_98, __tmp_99) => {
                    (*__tmp_99) = __tmp_98;
                    (*__tmp_99)
                }
            };
            let _stored: *const i32 =
                (&mut (*(values).element((0_usize))) as *mut i32).cast_const();
            observe_30(_assigned, _stored)
        }),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _assigned: i32 = match ({ 5 }, &mut (*(values).element((0_usize)))) {
                (__tmp_100, __tmp_101) => {
                    (*__tmp_101) = (*__tmp_101) + __tmp_100;
                    (*__tmp_101)
                }
            };
            let _stored: *const i32 =
                (&mut (*(values).element((0_usize))) as *mut i32).cast_const();
            observe_30(_assigned, _stored)
        }),
    );
}
static mut promoted_36: std::cell::LazyCell<i16> = std::cell::LazyCell::new(|| unsafe { 10_i16 });
static mut flag_37: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Record_38 {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Link_39 {
    pub next: *mut Link_39,
}
pub static mut selected_values_40: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct IndexedBinding {
    __empty: u8,
}
impl IndexedBinding {
    pub unsafe fn get_1_0(this: LvalueRef<Self>) -> LvalueRef<u32> {
        let this = (this.as_ptr() as *mut IndexedBinding);
        return LvalueRef::bind(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_40))
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_40))
                    [(0) as usize]) as usize],
        );
    }
}
pub unsafe fn test_binding_41() {
    let mut owner: IndexedBinding = <IndexedBinding>::default();
    let __decomp_42: *mut IndexedBinding = &mut owner;
    let value: *mut u32 =
        ((IndexedBinding::get_1_0(LvalueRef::bind(&raw mut (*__decomp_42)))).as_ptr() as *mut u32);
    let mut result: u32 = (match (
        { 1_u32 },
        &mut (*((IndexedBinding::get_1_0(LvalueRef::bind(&raw mut (*__decomp_42)))).as_ptr()
            as *mut u32)),
    ) {
        (__tmp_102, __tmp_103) => {
            (*__tmp_103) = (*__tmp_103).wrapping_add(__tmp_102);
            (*__tmp_103)
        }
    });
    libc::printf(
        c"binding compound %u %u\n".as_ptr() as *const libc::c_char,
        (result),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut selected_values_40))[(0) as usize]),
    );
}
pub static mut initializer_target_43: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 10_u32 });
pub unsafe fn mutate_initializer_44() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_43)) = 20_u32;
    return 1_u32;
}
pub static mut initializer_result_45: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe {
        ({
            let __tmp_104 = mutate_initializer_44();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_43)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_43))
                    .wrapping_add(__tmp_104);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_43))
        })
    });
pub unsafe fn test_alias_scopes_46(mut parameter: i16) {
    let mut p: *mut i16 = (&mut parameter as *mut i16);
    let mut result: i16 = ({
        let __tmp_105 = {
            (*p) = (-1_i32 as i16);
            0.5_f64
        };
        parameter = ((parameter as f64) + __tmp_105) as i16;
        parameter
    });
    libc::printf(
        c"parameter %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        (parameter as i32),
    );
    let mut local: i16 = 10_i16;
    let mut mutate: FnPtr<fn() -> f64> = lambda!(
        {
            let local: *mut i16 = &mut local;
        },
        || -> f64 {
            (*local) = (-1_i32 as i16);
            return 0.5_f64;
        }
    );
    result = ({
        let __tmp_106 = (mutate.call()).clone();
        local = ((local as f64) + __tmp_106) as i16;
        local
    });
    libc::printf(
        c"capture %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        (local as i32),
    );
    libc::printf(
        c"initializer %u %u\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_result_45)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut initializer_target_43)),
    );
}
pub unsafe fn test_boxed_array_47() {
    let mut a: [u32; 3] = [0_u32, 20_u32, 30_u32];
    let mut p: *mut u32 = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize]) as usize]),
    ) {
        (__tmp_107, __tmp_108) => {
            (*__tmp_108) = (*__tmp_108).wrapping_add(__tmp_107);
            (*__tmp_108)
        }
    });
    libc::printf(
        c"boxed compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (a[(0) as usize] as i32),
        ((*p) as i32),
    );
    a[(0) as usize] = 0_u32;
    i = 0;
    result = (match (
        { 1_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize]) as usize]),
    ) {
        (__tmp_109, __tmp_110) => {
            (*__tmp_110) = __tmp_109;
            (*__tmp_110)
        }
    });
    libc::printf(
        c"boxed simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (a[(0) as usize] as i32),
        ((*p) as i32),
    );
    result = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_48))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_48))[(0) as usize]) as usize]),
    ) {
        (__tmp_111, __tmp_112) => {
            (*__tmp_112) = (*__tmp_112).wrapping_add(__tmp_111);
            (*__tmp_112)
        }
    });
    libc::printf(
        c"static array %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_48))[(0) as usize] as i32),
    );
}
pub unsafe fn test_boxed_array_49() {
    let mut a: [i16; 3] = [0_i16, 20_i16, 30_i16];
    let mut p: *mut i16 = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: i16 = (match ({ 1 }, &mut (a[(a[(i.postfix_inc()) as usize]) as usize])) {
        (__tmp_113, __tmp_114) => {
            (*__tmp_114) = (((*__tmp_114) as i32) + __tmp_113) as i16;
            (*__tmp_114)
        }
    });
    libc::printf(
        c"boxed compound %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (a[(0) as usize] as i32),
        ((*p) as i32),
    );
    a[(0) as usize] = 0_i16;
    i = 0;
    result = (match (
        { 1_i16 },
        &mut (a[(a[(i.postfix_inc()) as usize]) as usize]),
    ) {
        (__tmp_115, __tmp_116) => {
            (*__tmp_116) = __tmp_115;
            (*__tmp_116)
        }
    });
    libc::printf(
        c"boxed simple %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (result as i32),
        (a[(0) as usize] as i32),
        ((*p) as i32),
    );
    result = (match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_50))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_50))[(0) as usize]) as usize]),
    ) {
        (__tmp_117, __tmp_118) => {
            (*__tmp_118) = (((*__tmp_118) as i32) + __tmp_117) as i16;
            (*__tmp_118)
        }
    });
    libc::printf(
        c"static array %d %d\n".as_ptr() as *const libc::c_char,
        (result as i32),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut saved_50))[(0) as usize] as i32),
    );
}
static mut saved_48: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
static mut saved_50: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 20_i16, 30_i16] });
pub static mut global_array_51: std::cell::LazyCell<[u32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32, 20_u32, 30_u32] });
pub static mut global_rows_52: std::cell::LazyCell<[[u32; 2]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u32, 10_u32], [20_u32, 30_u32]] });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct IndexedMember {
    pub key: i32,
    pub value: u32,
    pub promoted: i16,
}
pub static mut global_members_53: std::cell::LazyCell<[IndexedMember; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            IndexedMember {
                key: 0,
                value: 10_u32,
                promoted: 10_i16,
            },
            IndexedMember {
                key: 1,
                value: 20_u32,
                promoted: 20_i16,
            },
        ]
    });
pub unsafe fn test_local_members_54() {
    let mut a: [IndexedMember; 2] = [
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ];
    let mut p: *mut IndexedMember = a.as_mut_ptr();
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize].key) as usize].value),
    ) {
        (__tmp_119, __tmp_120) => {
            (*__tmp_120) = (*__tmp_120).wrapping_add(__tmp_119);
            (*__tmp_120)
        }
    });
    libc::printf(
        c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        (a[(0) as usize].value),
        (a[(1) as usize].value),
    );
    i = 0;
    match (
        { 1 },
        &mut (a[(a[(i.postfix_inc()) as usize].key) as usize].promoted),
    ) {
        (__tmp_121, __tmp_122) => {
            (*__tmp_122) = (((*__tmp_122) as i32) + __tmp_121) as i16;
        }
    };
    libc::printf(
        c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        (a[(0) as usize].promoted as i32),
        (a[(1) as usize].promoted as i32),
    );
    i = 0;
    result = (match (
        { 99_u32 },
        &mut (a[(a[(i.postfix_inc()) as usize].key) as usize].value),
    ) {
        (__tmp_123, __tmp_124) => {
            (*__tmp_124) = __tmp_123;
            (*__tmp_124)
        }
    });
    libc::printf(
        c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        (a[(0) as usize].value),
        (a[(1) as usize].value),
    );
    libc::printf(
        c"member alias %u\n".as_ptr() as *const libc::c_char,
        ((*p).value),
    );
}
pub unsafe fn test_global_members_55() {
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))
                [(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_125, __tmp_126) => {
            (*__tmp_126) = (*__tmp_126).wrapping_add(__tmp_125);
            (*__tmp_126)
        }
    });
    libc::printf(
        c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))[(0) as usize].value),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))[(1) as usize].value),
    );
    i = 0;
    match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))
                [(i.postfix_inc()) as usize]
                .key) as usize]
            .promoted),
    ) {
        (__tmp_127, __tmp_128) => {
            (*__tmp_128) = (((*__tmp_128) as i32) + __tmp_127) as i16;
        }
    };
    libc::printf(
        c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))[(0) as usize].promoted
            as i32),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))[(1) as usize].promoted
            as i32),
    );
    i = 0;
    result = (match (
        { 99_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))
                [(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_129, __tmp_130) => {
            (*__tmp_130) = __tmp_129;
            (*__tmp_130)
        }
    });
    libc::printf(
        c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))[(0) as usize].value),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_members_53))[(1) as usize].value),
    );
}
pub unsafe fn test_static_members_56() {
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_131, __tmp_132) => {
            (*__tmp_132) = (*__tmp_132).wrapping_add(__tmp_131);
            (*__tmp_132)
        }
    });
    libc::printf(
        c"member unsigned %d %u %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(0) as usize].value),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(1) as usize].value),
    );
    i = 0;
    match (
        { 1 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(i.postfix_inc()) as usize]
                .key) as usize]
            .promoted),
    ) {
        (__tmp_133, __tmp_134) => {
            (*__tmp_134) = (((*__tmp_134) as i32) + __tmp_133) as i16;
        }
    };
    libc::printf(
        c"member promoted %d %d %d\n".as_ptr() as *const libc::c_char,
        (i),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(0) as usize].promoted as i32),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(1) as usize].promoted as i32),
    );
    i = 0;
    result = (match (
        { 99_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(i.postfix_inc()) as usize]
                .key) as usize]
            .value),
    ) {
        (__tmp_135, __tmp_136) => {
            (*__tmp_136) = __tmp_135;
            (*__tmp_136)
        }
    });
    libc::printf(
        c"member simple %d %u %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(0) as usize].value),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut a_57))[(1) as usize].value),
    );
}
static mut a_57: std::cell::LazyCell<[IndexedMember; 2]> = std::cell::LazyCell::new(|| unsafe {
    [
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ]
});
pub static mut scoped_values_58: std::cell::LazyCell<[u32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [10_u32, 20_u32] });
pub static mut scoped_pointers_59: std::cell::LazyCell<[*mut u32; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_58)).as_mut_ptr()]
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct PointerSelector {
    pub ptr: *mut u32,
}
pub static mut scoped_record_60: std::cell::LazyCell<PointerSelector> =
    std::cell::LazyCell::new(|| unsafe {
        PointerSelector {
            ptr: (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_58)).as_mut_ptr(),
        }
    });
pub unsafe fn test_scoped_pointer_selectors_61() {
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut a: u32 = ({
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_pointers_59))[(i) as usize]
            .offset((j) as isize)) = 3_u32;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_pointers_59))[(i) as usize]
            .offset((j) as isize))
    });
    let mut b: u32 = ({
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut saved_62))[(i) as usize]
            .offset((j) as isize)) = 4_u32;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut saved_62))[(i) as usize]
            .offset((j) as isize))
    });
    let mut c: u32 = ({
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_record_60))
            .ptr
            .offset((j) as isize)) = 5_u32;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_record_60))
            .ptr
            .offset((j) as isize))
    });
    let mut d: u32 = ({
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut saved_record_63))
            .ptr
            .offset((j) as isize)) = 6_u32;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut saved_record_63))
            .ptr
            .offset((j) as isize))
    });
    libc::printf(
        c"scoped pointers %u %u %u %u %u\n".as_ptr() as *const libc::c_char,
        (a),
        (b),
        (c),
        (d),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_58))[(j) as usize]),
    );
}
static mut saved_62: std::cell::LazyCell<[*mut u32; 1]> = std::cell::LazyCell::new(|| unsafe {
    [(*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_58)).as_mut_ptr()]
});
static mut saved_record_63: std::cell::LazyCell<PointerSelector> =
    std::cell::LazyCell::new(|| unsafe {
        PointerSelector {
            ptr: (*std::cell::LazyCell::force_mut(&mut *&raw mut scoped_values_58)).as_mut_ptr(),
        }
    });
pub unsafe fn test_stable_containers_64() {
    let mut k: i32 = 1;
    let mut key: u8 = 3_u8;
    object!(buf, (CxxVector<u8>), |buf| Constructor::construct(
        (buf),
        ((2_usize), (&mut (10_u8)).bind_lvalue_const())
    ));
    match ({ (key as i32) }, &mut (*(buf).element((k as usize)))) {
        (__tmp_137, __tmp_138) => {
            (*__tmp_138) = (((*__tmp_138) as i32) ^ __tmp_137) as u8;
        }
    };
    let mut a: [u32; 2] = ([10_u32, 20_u32]);
    a[(k as usize)] = (a[(k as usize)]).wrapping_add((1_u32 as u32));
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ab".as_ptr()),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    s[(k as usize)] = ((s[(k as usize)] as i32) + 1) as libc::c_char;
    object!(owner, (Counts_65), |owner| {
        Constructor::construct(
            (&raw mut (*owner).counts),
            (
                (&mut (CxxInitializerList::new((&mut ([10_u32, 20_u32]) as *const u32), 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    match ({ 1_u32 }, &mut (*(owner.counts).element((k as usize)))) {
        (__tmp_139, __tmp_140) => {
            (*__tmp_140) = (*__tmp_140).wrapping_add(__tmp_139);
        }
    };
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((2_usize), (&mut (10)).bind_lvalue_const())
    ));
    object!(vector_values, (CxxVector<u32>), |vector_values| {
        Constructor::construct(
            (vector_values),
            ((2_usize), (&mut (10_u32)).bind_lvalue_const()),
        )
    });
    let vr: *mut CxxVector<u32> = &mut vector_values;
    match ({ 1_u32 }, &mut (*(*vr).element((k as usize)))) {
        (__tmp_141, __tmp_142) => {
            (*__tmp_142) = (*__tmp_142).wrapping_add(__tmp_141);
        }
    };
    object!(ps, (CxxVector<Pair_66>), |ps| Constructor::construct(
        (ps),
        (
            (2_usize),
            (&mut (Pair_66 { u: 10_u32, f: 20 })).bind_lvalue_const()
        )
    ));
    match ({ 1_u32 }, &mut ((*(ps).element((k as usize))).u)) {
        (__tmp_143, __tmp_144) => {
            (*__tmp_144) = (*__tmp_144).wrapping_add(__tmp_143);
        }
    };
    let mut compound: i32 = (match ({ 1 }, &mut (*(v).element((k as usize)))) {
        (__tmp_145, __tmp_146) => {
            (*__tmp_146) = (*__tmp_146) + __tmp_145;
            (*__tmp_146)
        }
    });
    let mut simple: i32 = (match ({ 2 }, &mut (*(v).element((k as usize)))) {
        (__tmp_147, __tmp_148) => {
            (*__tmp_148) = __tmp_147;
            (*__tmp_148)
        }
    });
    let mut member: i32 = (match ({ 4 }, &mut ((*(ps).element((k as usize))).f)) {
        (__tmp_149, __tmp_150) => {
            (*__tmp_150) = __tmp_149;
            (*__tmp_150)
        }
    });
    object!(g, (CxxVector<CxxVector<i32>>), |g| {
        temporary!(__tmp_151: CxxVector<i32> = ZeroInitialization::zero_init());
        Constructor::construct(
            (g),
            (
                (2_usize),
                (temporary!(
                    __tmp_151,
                    Constructor::construct(
                        (&raw mut __tmp_151),
                        ((2_usize), (&mut (10)).bind_lvalue_const())
                    )
                ))
                .bind_lvalue_const(),
            ),
        )
    });
    let mut nested: i32 = (match (
        { 5 },
        &mut (*(*(g).element((k as usize))).element((k as usize))),
    ) {
        (__tmp_152, __tmp_153) => {
            (*__tmp_153) = __tmp_152;
            (*__tmp_153)
        }
    });
    let mut row: [u32; 2] = [10_u32, 20_u32];
    let mut pointers: [*mut u32; 2] = [row.as_mut_ptr(), row.as_mut_ptr()];
    let mut rows: *mut *mut u32 = pointers.as_mut_ptr();
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut indirect: u32 = ({
        (*(*rows.offset((i) as isize)).offset((j) as isize)) = 3_u32;
        (*(*rows.offset((i) as isize)).offset((j) as isize))
    });
    libc::printf(
        c"containers %u %u %d %u %u %u %d %d %d %d %u\n".as_ptr() as *const libc::c_char,
        ((*(buf).element((k as usize))) as u32),
        (a[(k as usize)]),
        (s[(k as usize)] as i32),
        (*(owner.counts).element((k as usize))),
        (*(*vr).element((k as usize))),
        ((*(ps).element((k as usize))).u),
        (compound),
        (simple),
        (member),
        (nested),
        (indirect),
    );
    let mut it: RandomAccessIterator<i32> = (v).begin();
    let mut iterator_value: u32 = ((match (
        { 1_u32 },
        &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)),
    ) {
        (__tmp_154, __tmp_155) => {
            (*__tmp_155) = (((*__tmp_155) as u32).wrapping_add(__tmp_154)) as i32;
            (*__tmp_155)
        }
    }) as u32);
    object!(m, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_1());
    ( * ((std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut u32 ) ) = 10_u32 ;
    let mut mapped_value : u32 = ( match ({ 1_u32  }, &mut (( * ((std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut u32 ) ) )) { (__tmp_156, __tmp_157) => { (*__tmp_157) = (*__tmp_157) . wrapping_add ( __tmp_156 ) ;(*__tmp_157) } } ) ;
    libc::printf(
        c"nonflat values %u %u\n".as_ptr() as *const libc::c_char,
        (iterator_value),
        (mapped_value),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Counts_65 {
    pub counts: CxxVector<u32>,
}
impl Counts_65 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Counts_65>) {
        let _a0 = (_a0.as_ptr() as *mut Counts_65);
        Constructor::construct(
            (&raw mut (*this).counts),
            ((&mut (*_a0).counts).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).counts), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair_66 {
    pub u: u32,
    pub f: i32,
}
pub unsafe fn test_library_call_67() {
    let mut n: i32 = 0;
    let mut p: *mut i32 = (&mut n as *mut i32);
    n = ((((libc::puts((c"library call".as_ptr()))) >= (0)) as i32) + (1));
    libc::printf(c"library call %d\n".as_ptr() as *const libc::c_char, (*p));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_stable_containers_64();
    test_scoped_pointer_selectors_61();
    let mut a: [i32; 2] = [10, 20];
    let mut index: i32 = 1;
    let mut value: i32 = ({
        a[(index) as usize] = 99;
        a[(index) as usize]
    });
    libc::printf(
        c"stable index %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (index),
        (value),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    value = ({
        a[((index) - (1)) as usize] = 42;
        a[((index) - (1)) as usize]
    });
    libc::printf(
        c"stable arithmetic %d %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    let mut selector: Index_68 = Index_68 { value: 1 };
    value = ({
        a[(selector.value) as usize] = 88;
        a[(selector.value) as usize]
    });
    let mut rows: [[i32; 2]; 2] = [[1, 2], [3, 4]];
    let mut row_value: i32 = ({
        rows[(index) as usize][(index) as usize] = 55;
        rows[(index) as usize][(index) as usize]
    });
    libc::printf(
        c"stable composite %d %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (a[(1) as usize]),
        (row_value),
    );
    let alias: *mut i32 = &mut a[(0) as usize];
    (*alias) = 0;
    value = (match ({ 1 }, &mut (a[(*alias) as usize])) {
        (__tmp_158, __tmp_159) => {
            (*__tmp_159) = __tmp_158;
            (*__tmp_159)
        }
    });
    libc::printf(
        c"aliased index %d %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    let mut pointer: *mut i32 = a.as_mut_ptr();
    let reference: *mut [i32; 2] = &mut a;
    value = ({
        (*pointer.offset((index) as isize)) = 66;
        (*pointer.offset((index) as isize))
    });
    let mut reference_value: i32 = ({
        (*reference)[(index) as usize] = 77;
        (*reference)[(index) as usize]
    });
    let mut deref_value: i32 = ({
        (*pointer) = 55;
        (*pointer)
    });
    libc::printf(
        c"stable indirect %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (reference_value),
        (deref_value),
        (a[(0) as usize]),
        (a[(1) as usize]),
    );
    let mut indices: [i32; 2] = [1, 0];
    value = ({
        (*pointer.offset((selector.value) as isize)) = 55;
        (*pointer.offset((selector.value) as isize))
    });
    reference_value = ({
        (*reference)[(indices[(0) as usize]) as usize] = 44;
        (*reference)[(indices[(0) as usize]) as usize]
    });
    deref_value = ({
        (*(pointer.offset((selector.value) as isize))) = 33;
        (*(pointer.offset((selector.value) as isize)))
    });
    libc::printf(
        c"aggregate selectors %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (reference_value),
        (deref_value),
        (a[(1) as usize]),
    );
    let mut owner: Owner_69 = Owner_69 {
        values: [0, 20],
        index: 0,
    };
    value = (match (
        { 1 },
        &mut (owner.values[(owner.values[(0) as usize]) as usize]),
    ) {
        (__tmp_160, __tmp_161) => {
            (*__tmp_161) = __tmp_160;
            (*__tmp_161)
        }
    });
    reference_value = ({
        owner.values[(owner.index) as usize] = 11;
        owner.values[(owner.index) as usize]
    });
    libc::printf(
        c"owner selectors %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (reference_value),
        (owner.values[(0) as usize]),
        (owner.values[(1) as usize]),
    );
    let mut alias_selector: Index_68 = Index_68 { value: 0 };
    let mut member_alias: *mut i32 = (&mut alias_selector.value as *mut i32);
    value = (match (
        { 1 },
        &mut (*member_alias.offset((alias_selector.value) as isize)),
    ) {
        (__tmp_162, __tmp_163) => {
            (*__tmp_163) = __tmp_162;
            (*__tmp_163)
        }
    });
    libc::printf(
        c"member alias %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (alias_selector.value),
    );
    let mut self_index: i32 = 0;
    let mut self_: *mut i32 = (&mut self_index as *mut i32);
    value = (match ({ 1 }, &mut (*self_.offset((self_index) as isize))) {
        (__tmp_164, __tmp_165) => {
            (*__tmp_165) = __tmp_164;
            (*__tmp_165)
        }
    });
    libc::printf(
        c"aliased indirect %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (self_index),
    );
    let mut captured_index: i32 = 0;
    let mut captured_pointer: *mut i32 = (&mut captured_index as *mut i32);
    let mut assign_captured: FnPtr<fn() -> i32> = lambda!(
        {
            let captured_pointer: *mut *mut i32 = &mut captured_pointer;
            let captured_index: *mut i32 = &mut captured_index;
        },
        || -> i32 {
            return (match (
                { 10000 },
                &mut (*(*captured_pointer).offset((*captured_index) as isize)),
            ) {
                (__tmp_166, __tmp_167) => {
                    (*__tmp_167) = __tmp_166;
                    (*__tmp_167)
                }
            });
        }
    );
    value = (assign_captured.call()).clone();
    libc::printf(
        c"captured indirect %d %d\n".as_ptr() as *const libc::c_char,
        (value),
        (captured_index),
    );
    test_local_members_54();
    test_global_members_55();
    test_static_members_56();
    test_reference_members_11();
    test_reference_members_13();
    test_reference_members_15();
    test_pointer_elements_17();
    test_reference_pointer_19();
    test_reference_subfields_21();
    test_reference_subfields_24();
    test_captured_alias_27();
    test_6();
    test_7();
    test_8();
    test_comma_9();
    test_comma_10();
    let mut values: [u32; 2] = [10_u32, 20_u32];
    let ref_: *mut [u32; 2] = &mut values;
    let mut i: i32 = 0;
    let mut result: u32 = (match (
        { 5_u32 },
        &mut ((*({
            i.prefix_inc();
            (ref_).clone()
        }))[(0) as usize]),
    ) {
        (__tmp_168, __tmp_169) => {
            (*__tmp_169) = (*__tmp_169).wrapping_add(__tmp_168);
            (*__tmp_169)
        }
    });
    libc::printf(
        c"array reference %d %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        (values[(0) as usize]),
    );
    test_borrows_35();
    test_binding_41();
    test_library_call_67();
    test_alias_scopes_46(10_i16);
    test_boxed_array_47();
    test_boxed_array_49();
    let mut global_result: u32 = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_51))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_51))[(0) as usize])
                as usize]),
    ) {
        (__tmp_170, __tmp_171) => {
            (*__tmp_171) = (*__tmp_171).wrapping_add(__tmp_170);
            (*__tmp_171)
        }
    });
    libc::printf(
        c"global array %u %u\n".as_ptr() as *const libc::c_char,
        (global_result),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_array_51))[(0) as usize]),
    );
    i = 0;
    result = (match (
        { 1_u32 },
        &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_52))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_52))
                [(i.postfix_inc()) as usize][(0) as usize]) as usize][(0) as usize]),
    ) {
        (__tmp_172, __tmp_173) => {
            (*__tmp_173) = (*__tmp_173).wrapping_add(__tmp_172);
            (*__tmp_173)
        }
    });
    libc::printf(
        c"nested array %d %u %u %u\n".as_ptr() as *const libc::c_char,
        (i),
        (result),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_52))[(0) as usize]
            [(0) as usize]),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_rows_52))[(1) as usize]
            [(0) as usize]),
    );
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Index_68 {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Owner_69 {
    pub values: [i32; 2],
    pub index: i32,
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(i32, u32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, u32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pair_66 {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair_66 {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_28);
    std::cell::LazyCell::force(&*&raw const global_record_31);
    std::cell::LazyCell::force(&*&raw const targets_33);
    std::cell::LazyCell::force(&*&raw const cursor_34);
    std::cell::LazyCell::force(&*&raw const selected_values_40);
    std::cell::LazyCell::force(&*&raw const initializer_target_43);
    std::cell::LazyCell::force(&*&raw const initializer_result_45);
    std::cell::LazyCell::force(&*&raw const global_array_51);
    std::cell::LazyCell::force(&*&raw const global_rows_52);
    std::cell::LazyCell::force(&*&raw const global_members_53);
    std::cell::LazyCell::force(&*&raw const scoped_values_58);
    std::cell::LazyCell::force(&*&raw const scoped_pointers_59);
    std::cell::LazyCell::force(&*&raw const scoped_record_60);
}
