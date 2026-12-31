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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *mut (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *const (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>));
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    ) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = (key.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut (*key)), vec![0]));
            (&raw mut (*&raw mut (*this).value).1).write(vec![0]);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, Vec<libc::c_char>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl
    Downcast<
        std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
    > for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___
    {
        (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ )
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ );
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, Vec<libc::c_char>) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value as *mut (Vec<libc::c_char>, Vec<libc::c_char>) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_0 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_0 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *mut (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *const (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_std_basic_string_char___std_basic_string_char___value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_> for std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ) } }
impl Downcast<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ ) -> *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  { (derived_ptr!(__p, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____, __base) as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ ) } }
impl std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_0: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_0, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_0 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: __try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: u8,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).__empty).write(0);
    }
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 3]) {
        (&raw mut (*this).value_).write(
            (Box::leak(Box::new({
                let mut __tmp_1 = { (*value).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_1),
                    (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) as *mut Vec<libc::c_char>),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_std_basic_string_char__ {
    value_: *mut Vec<libc::c_char>,
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_optional_std_basic_string_char__>,
    ) {
        let other = (other.as_ptr() as *mut std_optional_std_basic_string_char__);
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        if !(((*other).value_).is_null()) {
            (*this).value_ = (Box::leak(Box::new(std::mem::replace(
                (&mut (*(*other).value_)),
                vec![0],
            ))) as *mut Vec<libc::c_char>);
        }
    }
    pub unsafe fn operator_arrow_24(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        return (*this).value_;
    }
}
impl Destructible for std_optional_std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable {
    __empty: u8,
}
impl std_cpp2rust_optional_unusable {}
impl std_optional_std_basic_string_char__ {}
pub unsafe fn take_6(__return: *mut Vec<libc::c_char>, x: LvalueRef<Vec<libc::c_char>>) {
    let x = (x.as_ptr() as *mut Vec<libc::c_char>);
    __return.write(std::mem::replace((&mut (*x)), vec![0]));
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S {
    pub a: Vec<libc::c_char>,
    pub n: i32,
}
impl S {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        (&raw mut (*this).a).write(std::mem::replace((&mut (*_a0).a), vec![0]));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(vec![0]);
        (&raw mut (*this).n).write(0_i32);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"aa".as_ptr()),
        (0..).take_while(|&i| *(c"aa".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut b: Vec<libc::c_char> = std::mem::replace((&mut a), vec![0]);
    let _dtor_b = DestroyGuard::new(&raw mut b);
    match (({
        (*libcc2rs::cout_unsafe()).put((((a).len() - 1) as u64));
        &raw mut (*libcc2rs::cout_unsafe())
    } as *mut Stream),)
    {
        (__tmp_2,) => {
            (*__tmp_2).put(((a).len() <= 1));
        }
    };
    {
        let __s =
            ::std::slice::from_raw_parts((c"x".as_ptr()), libc::strlen((c"x".as_ptr()))).to_vec();
        (a).append_chars(&__s);
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&a)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut c: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ccccccccccccccccccccccccccc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"ccccccccccccccccccccccccccc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    object!(d, (Vec<libc::c_char>), |d| take_6(
        d,
        LvalueRef::bind(&mut c),
    ));
    {
        {
            (*libcc2rs::cout_unsafe()).put((((c).len() - 1) as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        (c).pop();
        (c).push(('q' as libc::c_char));
        (c).push(0)
    };
    {
        match (({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&c)));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_3,) => {
                (*__tmp_3).put((((c).len() - 1) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
        Constructor::construct((v), ())
    });
    let mut e: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"e".as_ptr()),
        (0..).take_while(|&i| *(c"e".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_e = DestroyGuard::new(&raw mut e);
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut e).bind_rvalue());
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put((((e).len() - 1) as u64));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&e)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut __s =
            ::std::slice::from_raw_parts((c"z".as_ptr()), libc::strlen((c"z".as_ptr()))).to_vec();
        __s.push(0);
        (e) = __s;
    };
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<RvalueRef<Vec<libc::c_char>>>::bind(&mut e),),
    );
    {
        {
            (*libcc2rs::cout_unsafe()).put((((e).len() - 1) as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut s: S = S {
        a: std::slice::from_raw_parts(
            (c"ss".as_ptr()),
            (0..).take_while(|&i| *(c"ss".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        n: 1,
    };
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(t, S::constructor_3(RvalueRef::bind(&mut s)));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((((s.a).len() - 1) as u64));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&s.a)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"|".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __s =
            ::std::slice::from_raw_parts((c"w".as_ptr()), libc::strlen((c"w".as_ptr()))).to_vec();
        (s.a).append_chars(&__s);
    };
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put((((s.a).len() - 1) as u64));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&s.a)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut p: (Vec<libc::c_char>, i32) = (
        (std::slice::from_raw_parts(
            (c"pp".as_ptr()),
            (0..).take_while(|&i| *(c"pp".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec()),
        (1),
    );
    let _dtor_p = DestroyGuard::new(&raw mut p);
    object!(q, ((Vec<libc::c_char>, i32)), |q| Constructor::construct(
        (q),
        ((&mut p).bind_rvalue(),)
    ));
    {
        {
            (*libcc2rs::cout_unsafe()).put(((((p).0).len() - 1) as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        o,
        std_optional_std_basic_string_char__::constructor_6_1(&std::mem::transmute(*b"oo\0"))
    );
    object!(
        r,
        std_optional_std_basic_string_char__::constructor_5(RvalueRef::bind(&mut o))
    );
    {
        {
            let mut __tmp_4 = {
                (((*(std_optional_std_basic_string_char__::operator_arrow_24(LvalueRef::bind(
                    &raw mut o,
                )))
                .cast_const())
                .len()
                    - 1) as u64)
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_4));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut f: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"f".as_ptr()),
        (0..).take_while(|&i| *(c"f".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_f = DestroyGuard::new(&raw mut f);
    let mut g: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"g".as_ptr()),
        (0..).take_while(|&i| *(c"g".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_g = DestroyGuard::new(&raw mut g);
    {
        g = std::mem::replace((&mut f), vec![0]);
    };
    {
        match ((match (({
            (*libcc2rs::cout_unsafe()).put((((f).len() - 1) as u64));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_6,) => {
                (*__tmp_6).put(
                    ((f) == {
                        std::slice::from_raw_parts(
                            (c"".as_ptr()),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }),
                );
                &raw mut (*__tmp_6)
            }
        } as *mut Stream),)
        {
            (__tmp_5,) => {
                (*__tmp_5).put_str(
                    ::std::ffi::CStr::from_ptr(((f).as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __s =
            ::std::slice::from_raw_parts((c"k".as_ptr()), libc::strlen((c"k".as_ptr()))).to_vec();
        (f).insert_chars((0_usize), &__s);
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&f)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(m, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1());
    let mut h: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"h".as_ptr()),
        (0..).take_while(|&i| *(c"h".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_h = DestroyGuard::new(&raw mut h);
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ((((( { temporary!(__tmp_8 = std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ),) { (__tmp_7,) => { {( * __tmp_7 ) = std::mem::replace((&mut h ), vec![0]) ;
} } }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put((((h).len() - 1) as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut __begin1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((h).as_mut_ptr());
        let mut __end1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((h).as_mut_ptr().add((h).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut ch: libc::c_char =
                (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char));
            {
                (*libcc2rs::cout_unsafe()).put((ch));
            };
        }
    }
    basic_string_resize_7(LvalueRef::bind(&mut h), 2_usize, ('r' as libc::c_char));
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&h)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut x: Vec<libc::c_char> = (*(v).element((0_usize))).clone();
    let _dtor_x = DestroyGuard::new(&raw mut x);
    object!(y, (Vec<libc::c_char>), |y| exchange_8(
        y,
        LvalueRef::bind(&mut (*(v).element((0_usize)))),
        &std::mem::transmute(*b"ex\0"),
    ));
    {
        match ((match (({
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&x)));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&y)));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_10,) => {
                (*__tmp_10).put_str(&string_bytes((&(*(v).element((0_usize))))));
                &raw mut (*__tmp_10)
            }
        } as *mut Stream),)
        {
            (__tmp_9,) => {
                (*__tmp_9).put((((*(v).element((0_usize))).len() - 1) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    swap(
        (&mut *(v).element((0_usize))).bind_lvalue(),
        (&mut *(v).element((1_usize))).bind_lvalue(),
    );
    {
        match (({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*(v).element((0_usize))))));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_11,) => {
                (*__tmp_11).put_str(&string_bytes((&(*(v).element((1_usize))))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn exchange_8(
    __return: *mut Vec<libc::c_char>,
    object: LvalueRef<Vec<libc::c_char>>,
    value: *const [libc::c_char; 3],
) {
    let object = (object.as_ptr() as *mut Vec<libc::c_char>);
    let mut old: Vec<libc::c_char> = std::mem::replace((&mut (*object)), vec![0]);
    let _dtor_old = DestroyGuard::new(&raw mut old);
    {
        let mut __tmp_12 = { (*value).as_ptr() };
        let mut __s = ::std::slice::from_raw_parts((__tmp_12), libc::strlen((__tmp_12))).to_vec();
        __s.push(0);
        (*object) = __s;
    };
    __return.write(std::mem::replace((&mut old), vec![0]));
    return;
}
pub unsafe fn basic_string_resize_7(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut n: usize,
    mut c: libc::c_char,
) {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    if ((n) > ((*self_).len() - 1)) {
        {
            (*self_).splice(
                (*self_).len() - 1..(*self_).len() - 1,
                ::std::vec::from_elem(
                    (c),
                    ((n as u64).wrapping_sub((((*self_).len() - 1) as u64)) as usize) as usize,
                ),
            );
        };
    } else {
        {
            let mut __tmp_13 = { n };
            (*self_).pop();
            (*self_).resize((__tmp_13) as usize, 0);
            (*self_).push(0)
        };
    }
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace((&mut (*args)), vec![0]));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl CopyAssignable for std_optional_std_basic_string_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
