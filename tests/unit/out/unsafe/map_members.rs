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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *mut (i32, libc::c_char);
    type Reference = LvalueRef<(i32, libc::c_char)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *const (i32, libc::c_char);
    type Reference = LvalueRef<Const<(i32, libc::c_char)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { pub unsafe fn constructor_2(this: *mut Self, mut base: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , ) { (&raw mut (*this).base_).write(base ); } pub unsafe fn base ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ ); return ( * this ) . base_ ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this = (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ ); let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ( * this ) . base_ ;
;
;
std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut position ) , ) ;
return (((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ > { let this = (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ ); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { pub unsafe fn constructor_2(this: *mut Self, mut base: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , ) { (&raw mut (*this).base_).write(base ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (Vec<libc::c_char>, i32) { let this = (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ ); let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ = ( * this ) . base_ ;
;
;
std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_dec_8 ( LvalueRef::bind(&raw mut position ) , ) ;
return (((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const (Vec<libc::c_char>, i32) ) ) ;
} }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ >>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ );
    let b = (b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ );
    return {
        temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_1 = std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_ne_1(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        })
    };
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
pub struct std___cpp2rust_key_of_map_int__char_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__char_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, libc::c_char)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, libc::c_char));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__char__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ >::default() , } } } }
pub unsafe fn __cpp2rust_equal_2(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let b = (b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let mut i : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &i;
            temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        })
    } {
        if !(Cpp17EqualityComparable::is_equal(
            ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const (i32, libc::c_char))
                .bind_lvalue_const(),
            ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const (i32, libc::c_char))
                .bind_lvalue_const(),
        )) {
            return false;
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(&raw mut i),
        );
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(&raw mut j),
        );
    }
    return {
        temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &i;
            temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        })
    };
}
pub unsafe fn __cpp2rust_less_5(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let b = (b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let mut i : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &i;
            temporary!(__tmp_6 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_7 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        })
    } {
        if LessThanComparable::is_less(
            ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const (i32, libc::c_char))
                .bind_lvalue_const(),
            ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const (i32, libc::c_char))
                .bind_lvalue_const(),
        ) {
            return true;
        }
        if LessThanComparable::is_less(
            ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const (i32, libc::c_char))
                .bind_lvalue_const(),
            ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const (i32, libc::c_char))
                .bind_lvalue_const(),
        ) {
            return false;
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(&raw mut i),
        );
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(&raw mut j),
        );
    }
    return {
        temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &i;
            temporary!(__tmp_8 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_9 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
        })
    };
}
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
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, libc::c_char)>>) {
        let args = (args.as_ptr() as *const (i32, libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(i32, libc::c_char)>) {
        let args = (args.as_ptr() as *mut (i32, libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, libc::c_char)>) {
        let args = (args.as_ptr() as *mut (i32, libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, libc::c_char)>) {
        let args = (args.as_ptr() as *mut (i32, libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args: LvalueRef<(i32, libc::c_char)>) {
        let args = (args.as_ptr() as *mut (i32, libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<libc::c_char>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_2_7(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((0 as libc::c_char));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, libc::c_char),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__char__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__char__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = (key.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut (*key)), vec![0]));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, i32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_6(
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
pub unsafe fn __cpp2rust_tree_previous_7(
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
pub unsafe fn __cpp2rust_tree_replace_8(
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
pub unsafe fn __cpp2rust_tree_rotate_left_9(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_8(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_10(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_8(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_11(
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
                __cpp2rust_tree_rotate_left_9(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_10(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_10(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_9(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_12(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_13(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_6(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_7(link);
    }
    let mut child: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut parent: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut was_black: bool = false;
    if (((*link).left).is_null()) || (((*link).right).is_null()) {
        child = if !(((*link).left).is_null()) {
            (*link).left
        } else {
            (*link).right
        };
        parent = (*link).parent;
        was_black = !((*link).red);
        __cpp2rust_tree_replace_8(header, link, child);
    } else {
        let mut next: *mut std___cpp2rust_tree_link = (*link).right;
        'loop_: while !(((*next).left).is_null()) {
            next = (*next).left;
        }
        child = (*next).right;
        was_black = !((*next).red);
        if (((*next).parent) == (link)) {
            parent = next;
        } else {
            parent = (*next).parent;
            __cpp2rust_tree_replace_8(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_8(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_12((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_9(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_12(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_12(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_12(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_10(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_9(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_10(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_12(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_12(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_12(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_9(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_10(header, parent);
        }
        break;
    }
    if !((child).is_null()) {
        (*child).red = false;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, libc::c_char)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__char__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, libc::c_char) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__))
            .value as *mut (i32, libc::c_char));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        (*this).__link_ = __cpp2rust_tree_next_6((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_6((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *mut (i32, libc::c_char);
    type Reference = LvalueRef<(i32, libc::c_char)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(i32, libc::c_char)>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__char__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (i32, libc::c_char) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__))
            .value as *mut (i32, libc::c_char))
            .cast_const();
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
        (*this).__link_ = __cpp2rust_tree_next_6((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_6((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *const (i32, libc::c_char);
    type Reference = LvalueRef<Const<(i32, libc::c_char)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, i32) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
            .value as *mut (Vec<libc::c_char>, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        (*this).__link_ = __cpp2rust_tree_next_6((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_6((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        (*this).__link_ = __cpp2rust_tree_previous_7((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Vec<libc::c_char>, i32)>> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ );
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ );
        (*this).__link_ = __cpp2rust_tree_previous_7((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_4(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_14(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_3(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
impl std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { pub unsafe fn constructor_3_1(this: *mut Self, mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__char___false__0 ( LvalueRef::bind(this ) , first , last , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, libc::c_char)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (i32, libc::c_char)  = (( * values ) ).begin() ; let _last: *const (i32, libc::c_char)  = (( * values ) ).end() ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn operator_assign_12 ( this: LvalueRef<Self> , values : ParameterObject<CxxInitializerList<(i32, libc::c_char)> > , ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ > { let values = (values.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)> ); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (i32, libc::c_char)  = (( * values ) ).begin() ; let _last: *const (i32, libc::c_char)  = (( * values ) ).end() ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn begin_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); return ( ( ( * this ) . size_ ) == ( 0_usize ) ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); return ( * this ) . size_ ;
} pub unsafe fn key_comp ( this: LvalueRef<Const<Self>> , ) -> std_less_int_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); return ( * this ) . compare_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . compare_ ).bind_lvalue(), (& mut ( * other ) . compare_ ).bind_lvalue()) ;
} pub unsafe fn insert_33 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , value: RvalueRef<(i32, libc::c_char) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let value = (value.as_ptr() as *mut (i32, libc::c_char) ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(this ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_3(__p, RvalueRef::bind(value )) ;
__p } , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_36 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , value: RvalueRef<(i32, libc::c_char) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let value = (value.as_ptr() as *mut (i32, libc::c_char) ); return std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this ) , hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_3(__p, RvalueRef::bind(value )) ;
__p } , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , values : ParameterObject<CxxInitializerList<(i32, libc::c_char)> > , ) { let values = (values.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)> ); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); ( { let _first: *const (i32, libc::c_char)  = (( * values ) ).begin() ; let _last: *const (i32, libc::c_char)  = (( * values ) ).end() ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn erase_41 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_6 ( position . __link_ , ) ;
;
;
{ let __p = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_42 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); if { temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = & first ; temporary!(__tmp_10 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(this ) , ) ); operator_eq_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = & last ; temporary!(__tmp_11 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ); operator_eq_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_11 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = & first ; operator_ne_3 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_12, std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __tmp_12, LvalueRef::bind(temporary!(__tmp_13 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: erase_41 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __find_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __count_74_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_54 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_55 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_56 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_57 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, std___cpp2rust_tree_iterator_std_pair_const_int__char___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); __cpp2rust_tree_erase_13 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__ ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__char__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_7 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_11 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
{ let __p = node ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); { return { temporary!(__tmp_14: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_14, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_14 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__char__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_34_struct_std_pair_const_int__char__ref_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , value: LvalueRef<(i32, libc::c_char) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let value = (value.as_ptr() as *mut (i32, libc::c_char) ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this ) , __return , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_2(__p, LvalueRef::bind(value )) ;
__p } , ) ;
return ;
;
} pub unsafe fn insert_34_struct_std_pair_int__char__0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , value: RvalueRef<(i32, libc::c_char) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let value = (value.as_ptr() as *mut (i32, libc::c_char) ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this ) , __return , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_4(__p, RvalueRef::bind(value )) ;
__p } , ) ;
return ;
;
} pub unsafe fn insert_37_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__char___false__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = & first ; operator_ne_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_2(__p, LvalueRef::bind(& mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut (i32, libc::c_char) ) ) )) ;
__p } , ) } ) } ;
std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} } pub unsafe fn insert_37_class___gnu_cxx___normal_iterator_struct_std_pair_int__char__ptr__class_std_vector_struct_std_pair_int__char______0 ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<(i32, libc::c_char)> > , last : ParameterObject<RandomAccessIterator<(i32, libc::c_char)> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, libc::c_char)> ); let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, libc::c_char)> ); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); 'loop_: while NotEqualComparable::is_not_equal((first ).bind_lvalue_const(), (last ).bind_lvalue_const()) { { temporary!(__tmp_16: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_16 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_5(__p, LvalueRef::bind(& mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut (i32, libc::c_char) ) ) )) ;
__p } , ) } ) } ;
PrefixIncrement::prefix_increment((first ).bind_lvalue()).as_ptr() ;
} } pub unsafe fn insert_37_const_struct_std_pair_const_int__char__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, libc::c_char) , mut last : *const (i32, libc::c_char) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_17: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_17 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_1(__p, LvalueRef::bind(& ( * first ) )) ;
__p } , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} unsafe fn __count_74_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut last : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
'loop_: while ( ( link ) != ( last ) ) { 'for_body: { count .prefix_inc() ;
} link = __cpp2rust_tree_next_6 ( link , ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, i32)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: insert_37_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn rbegin_19 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: end_16 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn crbegin ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: end_17 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn rend_22 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: begin_13 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_7 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_11 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
{ let __p = node ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); { return { temporary!(__tmp_18: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_18, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_18 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_37_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_19: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_19 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: end_16 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(__p, LvalueRef::bind(& ( * first ) )) ;
__p } , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __lower_bound_71_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_int__char__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__char__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_> for std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ { unsafe fn upcast(__p: *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ) } }
impl Downcast<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___> for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ ) -> *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  { (derived_ptr!(__p, std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___, __base) as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ ) } }
impl std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(
        this: LvalueRef<Self>,
        key: RvalueRef<i32>,
    ) -> LvalueRef<libc::c_char> {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_20: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_20, std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_20 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn at_5(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<libc::c_char> {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *const i32);
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_21: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ =
                    &position;
                temporary!(__tmp_21 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_eq_14(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_21))
            })
        } {
            std::process::abort();
        }
        return LvalueRef::bind(
            &mut (*std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
                LvalueRef::bind(&raw const position),
            ))
            .1,
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<(i32, libc::c_char)>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>);
        {
            temporary!(__tmp_22: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_5(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_22 = ( * __a0 ) .clone() )) )
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        mut __a0: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
        mut __a1: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    ) {
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_3_1(&raw mut (*this).__base, __a0 , __a1 ) ;
    }
    pub unsafe fn emplace_7_int_char_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<libc::c_char>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut libc::c_char);
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: __try_emplace_12_int_char ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_9_char(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<libc::c_char>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut libc::c_char);
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: __try_emplace_12_int_char ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: __try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn insert_or_assign_11_char(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<libc::c_char>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut libc::c_char);
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_23: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ =
                    &position;
                temporary!(__tmp_23 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_ne_16(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_23))
            })
        } {
            (*std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
                LvalueRef::bind(&raw const position),
            ))
            .1 = (*value);
            __return.write(((position), (false)));
            return;
        }
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: emplace_7_int_char_0 ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_char(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<libc::c_char>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut libc::c_char);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_2_6(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_2_7(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___int__value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_> for std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ) } }
impl Downcast<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ ) -> *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  { (derived_ptr!(__p, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___, __base) as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ) } }
impl std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_24: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_24, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_24 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_9(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); { temporary!(__tmp_25: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::constructor_5(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_25 = ( * __a0 ) .clone() )) ) } ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: __try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
pub unsafe fn operator_eq_17(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let b = (b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    return ( ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ) == ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ) ) ) && ( __cpp2rust_equal_2 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
pub unsafe fn operator_ne_18(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let b = (b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    return !({
        let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ =
            a;
        operator_eq_17(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_lt_19(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let b = (b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    return __cpp2rust_less_5(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_gt_20(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let b = (b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    return __cpp2rust_less_5(LvalueRef::bind(b), LvalueRef::bind(a));
}
pub unsafe fn operator_le_21(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let b = (b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    return !(__cpp2rust_less_5(LvalueRef::bind(b), LvalueRef::bind(a)));
}
pub unsafe fn text_22(
    __return: *mut Vec<libc::c_char>,
    m: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) {
    let m = (m.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___);
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ =
                &__begin1;
            operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let entry : *const (i32, libc::c_char) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *const (i32, libc::c_char) ) ) ;
                {
                    (out).append_chars(&[
                        (((('0' as libc::c_char) as i32) + ((*entry).0)) as libc::c_char)
                    ]);
                };
                {
                    (out).append_chars(&[((*entry).1)]);
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    __return.write(std::mem::replace((&mut out), vec![0]));
    return;
}
pub unsafe fn construct_23() {
    object!(
        list,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |list| {
            temporary!(__tmp_27: [ (i32, libc::c_char) ; 4] = ZeroInitialization::zero_init());
            temporary!(__tmp_26: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(list, ParameterObject::bind(temporary!(__tmp_26 = CxxInitializerList::new(((temporary!(__tmp_27 = [ ((3 ), (( 'c' as libc::c_char ) )) , ((1 ), (( 'a' as libc::c_char ) )) , ((2 ), (( 'b' as libc::c_char ) )) , ((1 ), (( 'z' as libc::c_char ) )) , ] )  as *const (i32, libc::c_char) )), 4) )) )
        }
    );
    {
        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_28,
                text_22(&raw mut __tmp_28, LvalueRef::bind(&list),)
            )) == {
                std::slice::from_raw_parts(
                    (c"1a2b3c".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1a2b3c".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    object!(
        range,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |range| {
            temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_7(range, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut list . __base ) , ) , ( { temporary!(__tmp_29 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut list . __base ) , LvalueRef ::bind ( & mut __tmp_29 ) , ) } ) )
        }
    );
    {
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_30,
                text_22(&raw mut __tmp_30, LvalueRef::bind(&range),)
            )) == {
                std::slice::from_raw_parts(
                    (c"1a2b".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1a2b".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_32: [ (i32, libc::c_char) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_31: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_31 = CxxInitializerList::new(
                    (temporary!(__tmp_32 = [((4), ('d' as libc::c_char)),])
                        as *const (i32, libc::c_char)),
                    1
                )
            );
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: operator_assign_12 ( LvalueRef::bind(&raw mut range . __base ) , ParameterObject::bind(& mut __tmp_31) , )
        })
    };
    {
        temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_33,
                text_22(&raw mut __tmp_33, LvalueRef::bind(&range),)
            )) == {
                std::slice::from_raw_parts(
                    (c"4d".as_ptr()),
                    (0..).take_while(|&i| *(c"4d".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        )
    };
}
pub unsafe fn insert_24() {
    object!(
        m,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_1(
        )
    );
    assert!((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: empty ( LvalueRef::bind(&raw const m . __base ) , ) ));
    let mut value: (i32, libc::c_char) = ((1), ('a' as libc::c_char));
    {
        temporary!(__tmp_34: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_36: (i32, libc::c_char) = ZeroInitialization::zero_init());
        temporary!(__tmp_35: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        assert!((( ((*temporary!(__tmp_34, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_34_struct_std_pair_const_int__char__ref_0 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __tmp_34 , LvalueRef ::bind ( & mut value ) , ) ) ) ).1 ) && ( ! ( ((*temporary!(__tmp_35, ( { temporary!(__tmp_36 = ((1 ), (( 'b' as libc::c_char ) )) ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_33 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __tmp_35 , RvalueRef ::bind ( & mut __tmp_36 ) , ) } ) ) ) ).1 ) ) ))
    };
    {
        temporary!(__tmp_37: (i32, libc::c_char) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_37 = ((5), ('e' as libc::c_char)));
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_34_struct_std_pair_int__char__0 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_37 ) , )
            });
        }
    };
    {
        temporary!(__tmp_39: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_40: (i32, libc::c_char) = ZeroInitialization::zero_init());
        temporary!(__tmp_38: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_38 = ( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_39 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
__v } ; temporary!(__tmp_40 = ((7 ), (( 'g' as libc::c_char ) )) ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_36 ( LvalueRef::bind(&raw mut m . __base ) , _hint , RvalueRef ::bind ( & mut __tmp_40 ) , ) } ) ) ) ) ) , ) ) ).0 ) == ( 7 ) ) ))
    };
    object!(more, (CxxVector<(i32, libc::c_char)>), |more| {
        Constructor::construct(
            (more),
            ((&mut (CxxInitializerList::new(
                (&mut ([((2), ('b' as libc::c_char)), ((5), ('z' as libc::c_char))])
                    as *const (i32, libc::c_char)),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_41: RandomAccessIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_41 = (more).begin());
            temporary!(__tmp_42 = (more).end());
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_class___gnu_cxx___normal_iterator_struct_std_pair_int__char__ptr__class_std_vector_struct_std_pair_int__char______0 ( LvalueRef::bind(&raw mut m . __base ) , ParameterObject::bind(& mut __tmp_41) , ParameterObject::bind(& mut __tmp_42) , )
        })
    };
    {
        temporary!(__tmp_44: [ (i32, libc::c_char) ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_43: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_43 = CxxInitializerList::new(
                    (temporary!(
                        __tmp_44 = [((3), ('c' as libc::c_char)), ((4), ('d' as libc::c_char)),]
                    ) as *const (i32, libc::c_char)),
                    2
                )
            );
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_38 ( LvalueRef::bind(&raw mut m . __base ) , ParameterObject::bind(& mut __tmp_43) , )
        })
    };
    {
        temporary!(__tmp_45: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_45, text_22(&raw mut __tmp_45, LvalueRef::bind(&m),))) == {
                std::slice::from_raw_parts(
                    (c"1a2b3c4d5e7g".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1a2b3c4d5e7g".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_48: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_46: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
        assert!((( ! ( ((*temporary!(__tmp_46, ( { temporary!(__tmp_47 = 1 ); temporary!(__tmp_48 = ( 'A' as libc::c_char ) ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: insert_or_assign_11_char ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_46 , RvalueRef ::bind ( & mut __tmp_47 ) , RvalueRef ::bind ( & mut __tmp_48 ) , ) } ) ) ) ).1 ) ) && ( ( ( ( ( * ((( { temporary!(__tmp_49 = 1 ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_49 ) , ) } ) ).as_ptr() as *mut libc::c_char ) ) as i32 ) ) == ( ( ( 'A' as libc::c_char ) as i32 ) ) ) ) ))
    };
    {
        temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_52: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_50: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_54: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_55: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_53: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        assert!((( ((*temporary!(__tmp_50, ( { temporary!(__tmp_51 = 6 ); temporary!(__tmp_52 = ( 'f' as libc::c_char ) ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: insert_or_assign_11_char ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_50 , RvalueRef ::bind ( & mut __tmp_51 ) , RvalueRef ::bind ( & mut __tmp_52 ) , ) } ) ) ) ).1 ) && ( ! ( ((*temporary!(__tmp_53, ( { temporary!(__tmp_54 = 6 ); temporary!(__tmp_55 = ( 'x' as libc::c_char ) ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: try_emplace_9_char ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_53 , RvalueRef ::bind ( & mut __tmp_54 ) , RvalueRef ::bind ( & mut __tmp_55 ) , ) } ) ) ) ).1 ) ) ))
    };
}
pub unsafe fn lookup_25() {
    object!(
        m,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |m| {
            temporary!(__tmp_57: [ (i32, libc::c_char) ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_56: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(m, ParameterObject::bind(temporary!(__tmp_56 = CxxInitializerList::new(((temporary!(__tmp_57 = [ ((1 ), (( 'a' as libc::c_char ) )) , ((3 ), (( 'c' as libc::c_char ) )) , ((5 ), (( 'e' as libc::c_char ) )) , ] )  as *const (i32, libc::c_char) )), 3) )) )
        }
    );
    let constant : *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ = & m ;
    {
        temporary!(__tmp_58: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_58 = 3);
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: count ( LvalueRef::bind(&raw const m . __base ) , LvalueRef ::bind ( & mut __tmp_58 ) , )
            }) == (1_usize))
                && (({
                    temporary!(__tmp_59 = 4);
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: count ( LvalueRef::bind(&raw const m . __base ) , LvalueRef ::bind ( & mut __tmp_59 ) , )
                }) == (0_usize)))
        )
    };
    {
        temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_60: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_62: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_60 = ( { temporary!(__tmp_61 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_61 ) , ) } ) ) ) ) ) , ) ) ).0 ) == ( 3 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_62 = ( { temporary!(__tmp_63 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_63 ) , ) } ) ) ) ) ) , ) ) ).0 ) == ( 5 ) ) ) ))
    };
    {
        temporary!(__tmp_65: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_64: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_64 = ( { temporary!(__tmp_65 = 4 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_54 ( LvalueRef::bind(&raw const ( * constant ) . __base ) , LvalueRef ::bind ( & mut __tmp_65 ) , ) } ) ) ) ) ) , ) ) ).0 ) == ( 5 ) ) ))
    };
    {
        temporary!(__tmp_67: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_66: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_68: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_66 = ({
                        temporary!(__tmp_67 = 5);
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: upper_bound_56 ( LvalueRef::bind(&raw const ( * constant ) . __base ) , LvalueRef ::bind ( & mut __tmp_67 ) , )
                    })
                );
                temporary!(__tmp_68 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * constant ) . __base ) , ) );
                operator_eq_4(
                    LvalueRef::bind(&mut __tmp_66),
                    LvalueRef::bind(&mut __tmp_68),
                )
            })
        )
    };
    object!(
        range,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
        )),
        |range| {
            temporary!(__tmp_69: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_69 = 3);
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: equal_range_57 ( LvalueRef::bind(&raw mut m . __base ) , range , LvalueRef ::bind ( & mut __tmp_69 ) , )
            })
        }
    );
    assert!(
        (({
            let _first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = (range).0;
            let _last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = (range).1;
            distance_26(_first, _last)
        }) == (1_isize))
    );
    (*std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
        LvalueRef::bind(&raw const (range).0),
    ))
    .1 = ('C' as libc::c_char);
    {
        temporary!(__tmp_70: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_71: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_72: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_73: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( ( ( * ((( { temporary!(__tmp_70 = 3 ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_70 ) , ) } ) ).as_ptr() as *mut libc::c_char ) ) as i32 ) ) == ( ( ( 'C' as libc::c_char ) as i32 ) ) ) ) && ( ( { let __object = & ( * (temporary!(__tmp_71 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: key_comp ( LvalueRef::bind(&raw const m . __base ) , ) ) ) ) ; temporary!(__tmp_72 = 1 ); temporary!(__tmp_73 = 2 ); std_less_int_ :: operator_call ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_72 ) , LvalueRef ::bind ( & mut __tmp_73 ) , ) } ) ) ))
    };
}
pub unsafe fn erase_27() {
    object!(
        m,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |m| {
            temporary!(__tmp_75: [ (i32, libc::c_char) ; 4] = ZeroInitialization::zero_init());
            temporary!(__tmp_74: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(m, ParameterObject::bind(temporary!(__tmp_74 = CxxInitializerList::new(((temporary!(__tmp_75 = [ ((1 ), (( 'a' as libc::c_char ) )) , ((2 ), (( 'b' as libc::c_char ) )) , ((3 ), (( 'c' as libc::c_char ) )) , ((4 ), (( 'd' as libc::c_char ) )) , ] )  as *const (i32, libc::c_char) )), 4) )) )
        }
    );
    {
        temporary!(__tmp_77: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_78: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_80: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!((( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_76 = ( { let _first: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_77 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_78 = ( { temporary!(__tmp_79 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_79 ) , ) } ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: erase_42 ( LvalueRef::bind(&raw mut m . __base ) , _first , _last , ) } ) ) ) ) ) , ) ) ).0 ) == ( 3 ) ) ) && ( ((*temporary!(__tmp_80, text_22 ( &raw mut __tmp_80 , LvalueRef ::bind ( & m ) , ) ) ) ) == { std::slice::from_raw_parts((c"3c4d" .as_ptr() ), (0..).take_while(|&i| *(c"3c4d" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ))
    };
    object!(
        other,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |other| {
            temporary!(__tmp_82: [ (i32, libc::c_char) ; 1] = ZeroInitialization::zero_init());
            temporary!(__tmp_81: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(other, ParameterObject::bind(temporary!(__tmp_81 = CxxInitializerList::new(((temporary!(__tmp_82 = [ ((9 ), (( 'i' as libc::c_char ) )) , ] )  as *const (i32, libc::c_char) )), 1) )) )
        }
    );
    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: swap ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut other . __base ) , ) ;
    {
        temporary!(__tmp_83: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_84: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(__tmp_83, text_22(&raw mut __tmp_83, LvalueRef::bind(&m),))) == {
                std::slice::from_raw_parts(
                    (c"9i".as_ptr()),
                    (0..).take_while(|&i| *(c"9i".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) && ((*temporary!(
                __tmp_84,
                text_22(&raw mut __tmp_84, LvalueRef::bind(&other),)
            )) == {
                std::slice::from_raw_parts(
                    (c"3c4d".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"3c4d".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
        )
    };
    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(&raw mut m . __base ) , ) ;
    {
        temporary!(__tmp_85: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_86: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        assert!((( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: empty ( LvalueRef::bind(&raw const m . __base ) , ) ) && ( ( { temporary!(__tmp_85 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut m . __base ) , ) ); temporary!(__tmp_86 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) ); operator_eq_14 ( LvalueRef ::bind ( & mut __tmp_85 ) , LvalueRef ::bind ( & mut __tmp_86 ) , ) } ) ) ))
    };
}
pub unsafe fn compare_28() {
    object!(
        a,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |a| {
            temporary!(__tmp_88: [ (i32, libc::c_char) ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_87: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(a, ParameterObject::bind(temporary!(__tmp_87 = CxxInitializerList::new(((temporary!(__tmp_88 = [ ((1 ), (( 'a' as libc::c_char ) )) , ((2 ), (( 'b' as libc::c_char ) )) , ] )  as *const (i32, libc::c_char) )), 2) )) )
        }
    );
    object!(
        b,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_3(
            LvalueRef::bind(&a)
        )
    );
    assert!(
        ((({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_eq_17(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) && (!({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_ne_18(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }))) && ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_le_21(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }))
    );
    {
        temporary!(__tmp_89: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_89 = 2 ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: operator_index_4 ( LvalueRef::bind(&raw mut b ) , RvalueRef ::bind ( & mut __tmp_89 ) , ) } ) ).as_ptr() as *mut libc::c_char ) ) = ( 'c' as libc::c_char )
    };
    assert!(
        ((({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_ne_18(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) && ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_lt_19(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })) && ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & b ;
            operator_gt_20(LvalueRef::bind(_a), LvalueRef::bind(&a))
        }))
    );
}
pub unsafe fn reverse_29() {
    object!(m, (std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ), |m| { temporary!(__tmp_91: [ (Vec<libc::c_char>, i32) ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_90: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_9(m, ParameterObject::bind(temporary!(__tmp_90 = CxxInitializerList::new(((temporary!(__tmp_91 = [ ((std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (1 )) , ((std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (2 )) , ((std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (3 )) , ] )  as *const (Vec<libc::c_char>, i32) )), 3) )) )  });
    let mut keys: Vec<libc::c_char> = vec![0];
    let _dtor_keys = DestroyGuard::new(&raw mut keys);
    {
        let mut it : std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: rbegin_19 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while {
            temporary!(__tmp_92: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ = ZeroInitialization::zero_init());
            ({
                let _a: *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  = & it ;
                temporary!(__tmp_92 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: rend_22 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_92))
            })
        } {
            'for_body: {
                {
                    (keys ).append_chars(((( * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).0 ).chars());
                };
                (( * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 *= 2 ;
            }
            std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
        }
    }
    {
        temporary!(__tmp_93: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_94: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ = ZeroInitialization::zero_init());
        assert!((( ( (keys ) == { std::slice::from_raw_parts((c"cba" .as_ptr() ), (0..).take_while(|&i| *(c"cba" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( ( ( ( * ((( { temporary!(__tmp_93 = std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_93 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 6 ) ) ) ) && ( ( ( (( * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_94 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: crbegin ( LvalueRef::bind(&raw const m . __base ) , ) ) ) ) ) , ) ) ).1 ) == ( 6 ) ) ) ))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    construct_23();
    insert_24();
    lookup_25();
    erase_27();
    compare_28();
    reverse_29();
    return 0;
}
pub unsafe fn distance_between_30(
    mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while ({
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = &first;
        operator_ne_16(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_inc_6(
            LvalueRef::bind(&raw mut first),
        );
    }
    return n;
}
pub unsafe fn distance_26(
    mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
) -> isize {
    return distance_between_30(first, last, InputIteratorTag);
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type IndirectionResult = LvalueRef<(i32, libc::c_char)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, libc::c_char)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, libc::c_char))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, libc::c_char)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, libc::c_char)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, libc::c_char))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
