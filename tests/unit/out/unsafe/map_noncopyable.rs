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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false__ { type DifferenceType = isize ; type ValueType = (i32, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (i32, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(i32, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____true__ { type DifferenceType = isize ; type ValueType = (i32, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (i32, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(i32, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int___ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn key(
        value: LvalueRef<Const<(i32, std_unique_ptr_int__std_default_delete_int__)>>,
    ) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, std_unique_ptr_int__std_default_delete_int__));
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int______std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ {}
impl std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<*mut i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
                &raw mut (*&raw mut (*this).value).1,
                (*args),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            std_unique_ptr_int__std_default_delete_int__::constructor_1_2(
                &raw mut (*&raw mut (*this).value).1,
            );
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, std_unique_ptr_int__std_default_delete_int__),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl
    Downcast<
        std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____,
    > for std___cpp2rust_tree_link
{
    unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____{
        (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ )
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ );
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(i32, std_unique_ptr_int__std_default_delete_int__) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (i32, std_unique_ptr_int__std_default_delete_int__) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ) ) . value as *mut (i32, std_unique_ptr_int__std_default_delete_int__) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_0 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_0 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (i32, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (i32, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(i32, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (i32, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (i32, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(i32, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_6(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_7(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __find_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_int__std_unique_ptr_int___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_unique_ptr_int___value_compare {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_> for std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ { unsafe fn upcast(__p: *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ) } }
impl Downcast<std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____> for std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ ) -> *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____  { (derived_ptr!(__p, std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____, __base) as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ) } }
impl std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = (this.as_ptr() as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); let key = (key.as_ptr() as *mut i32 ); return LvalueRef ::bind ( { temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_0, std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = (this.as_ptr() as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); let key = (key.as_ptr() as *const i32 ); let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) } ) } { std::process::abort() ;
} return LvalueRef ::bind ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , ) ) ).1 ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn emplace_7_int_int_ptr_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<i32 >, value: RvalueRef<*mut i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); let key = (key.as_ptr() as *mut i32 ); let value = (value.as_ptr() as *mut *mut i32 ); std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ :: __try_emplace_12_int_int_ptr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
return ;
;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ :: __try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_int_int_ptr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<i32 >, args: RvalueRef<*mut i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); let key = (key.as_ptr() as *mut i32 ); let args = (args.as_ptr() as *mut *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____::constructor_2_1(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
return ;
;
} unsafe fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_unique_ptr_int__std_default_delete_int____::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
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
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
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
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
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
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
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
    pub unsafe fn constructor_1_2(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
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
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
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
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        ({
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ :: __assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_8(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____::constructor_1());
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_2 = 1);
                temporary!(__tmp_3 = (Box::leak(Box::new(4)) as *mut i32));
                std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ :: emplace_7_int_int_ptr_0 ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_2 ) , RvalueRef ::bind ( & mut __tmp_3 ) , )
            });
        }
    };
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_4: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_4,
                ({
                    temporary!(__tmp_5 = 3);
                    make_unique_8(&raw mut __tmp_4, RvalueRef::bind(&mut __tmp_5))
                })
            );
            assign!(( * ((( { temporary!(__tmp_6 = 2 ); std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_6 ) , ) } ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) )  = RvalueRef(__tmp_4))
        })
    };
    {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((( { temporary!(__tmp_7 = 1 ); std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 ) ) ) , )
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_  = & __begin1 ;
            operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_9 : *mut (i32, std_unique_ptr_int__std_default_delete_int__) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, std_unique_ptr_int__std_default_delete_int__) ) ) ;
                let k: *const i32 = &mut *(*__decomp_9).get_mut::<0>();
                let v: *mut std_unique_ptr_int__std_default_delete_int__ =
                    &mut *(*__decomp_9).get_mut::<1>();
                libc::printf(
                    c"%d %d\n".as_ptr() as *const libc::c_char,
                    (*k),
                    (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                        LvalueRef::bind(&raw const (*v)),
                    ))
                    .as_ptr() as *mut i32)),
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    object!(n, std_map_int__std_unique_ptr_int__std_default_delete_int____std_less_int___std_allocator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____::constructor_4(RvalueRef::bind(& mut m )));
    libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char , ( std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ :: size ( LvalueRef::bind(&raw const n . __base ) , ) ) , ) ;
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { type IndirectionResult = LvalueRef<(i32, std_unique_ptr_int__std_default_delete_int__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(i32, std_unique_ptr_int__std_default_delete_int__) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (i32, std_unique_ptr_int__std_default_delete_int__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_int__std_pair_const_int__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_int__std_unique_ptr_int__std_default_delete_int_____std_less_int___true_::copy_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {}
