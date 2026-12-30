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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__double___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__double___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__double___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__double___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, f64);
    type Pointer = *mut (i32, f64);
    type Reference = LvalueRef<(i32, f64)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__double___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__double___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__double___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__double___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, f64);
    type Pointer = *const (i32, f64);
    type Reference = LvalueRef<Const<(i32, f64)>>;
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
pub struct std___cpp2rust_key_of_map_int__double_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__double_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, f64)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, f64));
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__double__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__double__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__double____std_pair_const_int__double__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__double__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, f64)>>) {
        let args = (args.as_ptr() as *const (i32, f64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__double__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_f64);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__double__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, f64),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__double__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__double__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__double__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__double__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__double__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__double__)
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, f64)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__double___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__double__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__double__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, f64) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__double___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__double__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__double__))
            .value as *mut (i32, f64));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__double___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__double___false_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__double___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, f64);
    type Pointer = *mut (i32, f64);
    type Reference = LvalueRef<(i32, f64)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__double___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__double___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__double___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, f64);
    type Pointer = *const (i32, f64);
    type Reference = LvalueRef<Const<(i32, f64)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_6(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__double___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__double___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__double___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__double___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__double___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__double___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__double___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__double_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__double__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__double___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__double__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__double__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__double__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__double__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_int__double__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__double__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_> for std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ { unsafe fn upcast(__p: *mut std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ) } }
impl Downcast<std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___> for std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ ) -> *mut std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___  { (derived_ptr!(__p, std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___, __base) as *mut std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ ) } }
impl std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<f64> {
        let this = (this.as_ptr() as *mut std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ );
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_int__double___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_0, std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ );
        std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ );
        std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__double___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ );
        let key = (key.as_ptr() as *mut i32);
        std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ :: __try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__double___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ );
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__double__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__double__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).x) == ((*o).x));
    }
}
pub unsafe fn find_and_fill_scalars_7() {
    let mut x: i32 = 6;
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_1 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_2 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <i32 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&x).bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
        }
    };
    (*(v).element((2_usize))) = 1;
    x = 1;
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_3, {
                    let __it = (temporary!(__tmp_4 = (v).begin()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_5 = (v).end()))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&x).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_3), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_6,
                    Addition::addition(
                        (&raw mut __tmp_6),
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(2_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_7,
                    match (
                        (&mut ((v).begin()) as *mut RandomAccessIterator<i32>),
                        (&mut ((v).end()) as *mut RandomAccessIterator<i32>),
                        (&mut *(v).element((3_usize)) as *const i32),
                    ) {
                        (__tmp_8, __tmp_9, __tmp_10) => {
                            {
                                let __it = (__tmp_8).bind_parameter_object().as_ptr();
                                let __last = (__tmp_9).bind_parameter_object().as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_10)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_7), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut ((v).begin())).bind_lvalue_const()
            ))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    CxxVector::push_back((&mut v).bind_lvalue(), (1));
    CxxVector::push_back((&mut v).bind_lvalue(), (2));
    CxxVector::push_back((&mut v).bind_lvalue(), (3));
    let mut v_begin: RandomAccessIterator<i32> = (v).begin();
    let mut v_end: RandomAccessIterator<i32> = (v).end();
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_12 = 2) as *const i32),) {
            (__tmp_11,) => {
                let __it = (temporary!(
                    __tmp_13,
                    Constructor::construct(
                        (&raw mut __tmp_13),
                        ((&mut v_begin).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_14,
                    Constructor::construct(
                        (&raw mut __tmp_14),
                        ((&mut v_end).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(*__tmp_11)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct((it), (__it.bind_rvalue(),));
            }
        }
    });
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (&mut ((v).end())).bind_lvalue_const(),
    );
    object!(m, std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___::constructor_1());
    {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_15 = 1 ); std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_15 ) , ) } ) ).as_ptr() as *mut f64 ) ) = 1_f64
    };
    {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_16 = 2 ); std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_16 ) , ) } ) ).as_ptr() as *mut f64 ) ) = 2_f64
    };
    {
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_17 = 3 ); std_map_int__double__std_less_int___std_allocator_std_pair_const_int__double___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_17 ) , ) } ) ).as_ptr() as *mut f64 ) ) = 3_f64
    };
    let mut m_begin : std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ = std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
    let mut m_end : std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ = std___cpp2rust_tree_int__std_pair_const_int__double___std___cpp2rust_key_of_map_int__double___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
    let mut m_result_true: bool = ({
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ = &m_begin;
        operator_ne_6(LvalueRef::bind(_a), LvalueRef::bind(&m_end))
    });
    {
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((v_result_true)
                && (m_result_true)
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_18,
                        match ((&mut (2) as *const i32),) {
                            (__tmp_19,) => {
                                {
                                    let __it = (temporary!(__tmp_20 = (v).begin()))
                                        .bind_parameter_object()
                                        .as_ptr();
                                    let __last = (temporary!(__tmp_21 = (v).begin()))
                                        .bind_parameter_object()
                                        .as_ptr();
                                    while NotEqualComparable::is_not_equal(
                                        __it.bind_lvalue_const(),
                                        __last.bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                        (&(*__tmp_19)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                    }
                                    Constructor::construct(
                                        (&raw mut __tmp_18),
                                        (__it.bind_rvalue(),),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (&mut ((v).begin())).bind_lvalue_const()
                )))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_22,
                    match ((&mut (4) as *const i32),) {
                        (__tmp_23,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_24,
                                    Addition::addition(
                                        (&raw mut __tmp_24),
                                        (&mut ((w).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(__tmp_25 = (w).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_23)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_22), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_26,
                    Addition::addition(
                        (&raw mut __tmp_26),
                        (&mut ((w).begin())).bind_lvalue_const(),
                        (&(3_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_27,
                    match ((&mut (1) as *const i32),) {
                        (__tmp_28,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_29,
                                    Addition::addition(
                                        (&raw mut __tmp_29),
                                        (&mut ((w).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(__tmp_30 = (w).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_28)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_27), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut ((w).end())).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_31,
                    match ((&mut (5) as *const i32),) {
                        (__tmp_32,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_33,
                                    Addition::addition(
                                        (&raw mut __tmp_33),
                                        (&mut ((w).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_34,
                                    Addition::addition(
                                        (&raw mut __tmp_34),
                                        (&mut ((w).begin())).bind_lvalue_const(),
                                        (&(4_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_32)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_31), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_35,
                    Addition::addition(
                        (&raw mut __tmp_35),
                        (&mut ((w).begin())).bind_lvalue_const(),
                        (&(4_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(p, (CxxVector<P>), |p| Constructor::construct(
        (p),
        ((&mut (CxxInitializerList::new(
            (&mut ([P { x: 0 }, P { x: 1 }, P { x: 2 },]) as *const P),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_38: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_36,
                    match ((&mut (P { x: 1 }) as *const P),) {
                        (__tmp_37,) => {
                            {
                                let __it = (temporary!(__tmp_38 = (p).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_39 = (p).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_37)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_36), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_40,
                    Addition::addition(
                        (&raw mut __tmp_40),
                        (&mut ((p).begin())).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    find_and_fill_scalars_7();
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for P {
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_
{
    type IndirectionResult = LvalueRef<(i32, f64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, f64)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, f64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_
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
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__double___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
