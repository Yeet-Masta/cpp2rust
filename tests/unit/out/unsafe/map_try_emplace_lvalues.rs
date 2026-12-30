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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *mut (i32, Item);
    type Reference = LvalueRef<(i32, Item)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *const (i32, Item);
    type Reference = LvalueRef<Const<(i32, Item)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *mut (i32, *mut i32);
    type Reference = LvalueRef<(i32, *mut i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *const (i32, *mut i32);
    type Reference = LvalueRef<Const<(i32, *mut i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *mut (i32, Held);
    type Reference = LvalueRef<(i32, Held)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *const (i32, Held);
    type Reference = LvalueRef<Const<(i32, Held)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *const (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<Const<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *mut (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<(i32, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *const (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std___cpp2rust_key_of_map_int__Item_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__Item_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Item)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Item));
        return LvalueRef::bind(&(*value).0);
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
pub struct std___cpp2rust_key_of_map_int__int_ptr_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ptr_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, *mut i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, *mut i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__Held_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__Held_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Held)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Held));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__ { pub unsafe fn key ( value: LvalueRef<Const<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >>, ) -> LvalueRef<Const<i32 >> { let value = (value.as_ptr() as *const (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>));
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
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ { __node_ : std::ptr::null_mut() , } } } }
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
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ { __node_ : std::ptr::null_mut() , } } } }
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item__ >::default() , } } } }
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char___ >::default() , } } } }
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
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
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
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, Item)>>) {
        let args = (args.as_ptr() as *const (i32, Item));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: LvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Item::constructor_2(
                &raw mut (*&raw mut (*this).value).1,
                LvalueRef::bind(args_2),
                (*args_3),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(<Item>::default());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Item),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Item__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__Item__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__)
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
        args: LvalueRef<u32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u8);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(((*args) as u32));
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
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, *mut i32)>>) {
        let args = (args.as_ptr() as *const (i32, *mut i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<*mut i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, *mut i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, Held)>>) {
        let args = (args.as_ptr() as *const (i32, Held));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_2(&raw mut (*&raw mut (*this).value).1, LvalueRef::bind(args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_2(&raw mut (*&raw mut (*this).value).1, LvalueRef::bind(args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(<Held>::default());
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_5(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: *const [i32; 2],
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_3(&raw mut (*&raw mut (*this).value).1, args_2, (*args_3));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: *mut [i32; 2],
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_3(&raw mut (*&raw mut (*this).value).1, args_2, (*args_3));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_7(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_2(&raw mut (*&raw mut (*this).value).1, LvalueRef::bind(args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Held),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Held__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__Held__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<i32 >>, args_2: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_3: RvalueRef<i32 >, ) { let key = (key.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__ ); let args_3 = (args_3.as_ptr() as *mut i32 ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
pair_construct_0 ( &raw mut (*&raw mut (*this).value).1 , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        i32,
        (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
    ) {
        let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: *const [libc::c_char; 9],
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write({
                let mut __tmp_0 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_0),
                    (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1)
                .write(std::mem::replace((&mut (*args)), vec![0]));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Vec<libc::c_char>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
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
pub unsafe fn __cpp2rust_tree_is_black_7(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_8(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_1(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_2(link);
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
        __cpp2rust_tree_replace_3(header, link, child);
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
            __cpp2rust_tree_replace_3(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_3(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_7((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_4(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_7(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_7(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_7(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_5(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_4(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_5(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_7(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_7(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_7(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_4(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_5(header, parent);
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
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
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
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Item)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Item__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Item) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Item__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__))
            .value as *mut (i32, Item));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *mut (i32, Item);
    type Reference = LvalueRef<(i32, Item)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *const (i32, Item);
    type Reference = LvalueRef<Const<(i32, Item)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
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
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, *mut i32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, *mut i32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__))
            .value as *mut (i32, *mut i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *mut (i32, *mut i32);
    type Reference = LvalueRef<(i32, *mut i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *const (i32, *mut i32);
    type Reference = LvalueRef<Const<(i32, *mut i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Held)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Held__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Held) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Held__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__))
            .value as *mut (i32, Held));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *mut (i32, Held);
    type Reference = LvalueRef<(i32, Held)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *const (i32, Held);
    type Reference = LvalueRef<Const<(i32, Held)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) ) . value as *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_1 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_1 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *const (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<Const<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(i32, Vec<libc::c_char>)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___))
            .value as *mut (i32, Vec<libc::c_char>));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_1((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (i32, Vec<libc::c_char>);
    type Pointer = *mut (i32, Vec<libc::c_char>);
    type Reference = LvalueRef<(i32, Vec<libc::c_char>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (i32, Vec<libc::c_char>);
    type Pointer = *const (i32, Vec<libc::c_char>);
    type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_10(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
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
} pub unsafe fn erase_41 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_1 ( position . __link_ , ) ;
;
;
{ let __p = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_42 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); if { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(this ) , ) ); operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & last ; temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ); operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; operator_ne_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_3, std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __tmp_3, LvalueRef::bind(temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_41 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_43 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) ), |range| std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: equal_range_57 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_42 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_55 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_57 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); __cpp2rust_tree_erase_8 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) ;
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
} unsafe fn __upper_bound_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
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
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Item__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Item__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_2 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_6 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Item__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Item__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Item__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
} previous = __cpp2rust_tree_previous_2 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_6 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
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
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_2 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_6 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Held__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Held__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_2 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_6 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Held__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Held__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Held__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_2 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_6 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_2 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_6 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_int__Item__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Item__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_> for std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ { unsafe fn upcast(__p: *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ) } }
impl Downcast<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___> for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ ) -> *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___  { (derived_ptr!(__p, std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___, __base) as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ ) } }
impl std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Item> {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_5: (std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_5, std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_5 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: __try_emplace_12_const_int_ref_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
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
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_6, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_6 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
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
    pub unsafe fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_const_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_const_int_ref_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), LvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_4(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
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
    pub unsafe fn try_emplace_8_unsigned_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u32);
        std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: __try_emplace_12_const_int_ref_unsigned_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_unsigned_char_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u8);
        std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: __try_emplace_12_const_int_ref_unsigned_char_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_unsigned_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), LvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_unsigned_char_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u8);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), LvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int_ptr__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int_ptr__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_> for std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ { unsafe fn upcast(__p: *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ) } }
impl Downcast<std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___> for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ ) -> *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___  { (derived_ptr!(__p, std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___, __base) as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ ) } }
impl std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_int_ptrref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut *mut i32);
        std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ :: __try_emplace_12_const_int_ref_int_ptrref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ptrref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), LvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__Held__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Held__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_> for std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ { unsafe fn upcast(__p: *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ) } }
impl Downcast<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___> for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ ) -> *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___  { (derived_ptr!(__p, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___, __base) as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ ) } }
impl std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Held> {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_7: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_7, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_7 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: __try_emplace_12_const_int_ref_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: __try_emplace_12_const_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_const_int__ref_arr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *const [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: __try_emplace_12_const_int_ref_const_int__ref_arr2arr_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , args_1 , RvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_intarr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *mut [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: __try_emplace_12_const_int_ref_intarr2arr_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , args_1 , RvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *const i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: __try_emplace_12_const_int_ref_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), LvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_4(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_const_int__ref_arr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *const [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_5(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), args_1 , RvalueRef::bind(args_2 )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_intarr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *mut [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_6(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), args_1 , RvalueRef::bind(args_2 )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_7(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), LvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_pair_std_unique_ptr_Noncopy___int___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_pair_std_unique_ptr_Noncopy___int___value_compare {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_> for std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { unsafe fn upcast(__p: *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ) } }
impl Downcast<std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____> for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ ) -> *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____  { (derived_ptr!(__p, std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____, __base) as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ) } }
impl std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) , key: LvalueRef<Const<i32 >>, args_1: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_2: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); let key = (key.as_ptr() as *const i32 ); let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__ ); let args_2 = (args_2.as_ptr() as *mut i32 ); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ :: __try_emplace_12_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) , key: LvalueRef<Const<i32 >>, args_1: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_2: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); let key = (key.as_ptr() as *const i32 ); let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__ ); let args_2 = (args_2.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___::constructor_2_1(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_basic_string_char___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_> for std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { unsafe fn upcast(__p: *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ) } }
impl Downcast<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ ) -> *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____  { (derived_ptr!(__p, std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____, __base) as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ) } }
impl std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8_const_char__ref_arr9arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args : *const [ libc::c_char ; 9] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ :: __try_emplace_12_const_int_ref_const_char__ref_arr9arr ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , args , ) ;
return ;
;
} pub unsafe fn try_emplace_8_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ :: __try_emplace_12_const_int_ref_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_int_ref_const_char__ref_arr9arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args : *const [ libc::c_char ; 9] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), args ) ;
__p } , ) ), (true )) ) ;
return ;
;
} unsafe fn __try_emplace_12_const_int_ref_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Temporary_ {
    __empty: u8,
}
impl std_default_delete_Temporary_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Temporary) {
        let this = (this.as_ptr() as *const std_default_delete_Temporary_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Temporary>()) > (0_usize)),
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Nested_ {
    __empty: u8,
}
impl std_default_delete_Nested_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Nested) {
        let this = (this.as_ptr() as *const std_default_delete_Nested_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Nested>()) > (0_usize)),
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    __empty: u8,
}
impl std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
    ) {
        let this = (this.as_ptr()
            as *const std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std_unique_ptr_Temporary__std_default_delete_Temporary__>())
                > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Noncopy_ {
    __empty: u8,
}
impl std_default_delete_Noncopy_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Noncopy) {
        let this = (this.as_ptr() as *const std_default_delete_Noncopy_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Noncopy>()) > (0_usize)),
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
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Temporary,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub pointer_: *mut Temporary,
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Temporary) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Temporary) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        let mut deleter: std_default_delete_Temporary_ = <std_default_delete_Temporary_>::default();
        std_default_delete_Temporary_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Temporary) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        let mut old: *mut Temporary = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Temporary_ptr_struct_std_default_delete_struct_Temporary__1(
        this: LvalueRef<Self>,
        mut p: *mut Temporary,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub pointer_: *mut Nested,
}
impl std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Nested) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Nested) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_);
        let mut deleter: std_default_delete_Nested_ = <std_default_delete_Nested_>::default();
        std_default_delete_Nested_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_
{
    pub pointer_: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ ); let mut deleter : std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ = <std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ >::default() ;
;
;
std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Noncopy,
        _a1: LvalueRef<std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub pointer_: *mut Noncopy,
}
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Noncopy) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Noncopy) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_);
        let mut deleter: std_default_delete_Noncopy_ = <std_default_delete_Noncopy_>::default();
        std_default_delete_Noncopy_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Temporary) {
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    data_: std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_,
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Temporary__std_default_delete_Temporary__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Temporary> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Temporary {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Temporary {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Temporary {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        let mut p: *mut Temporary = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Temporary = (*this).data_.pointer_;
                std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        let other =
            (other.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        ({
            let _p: *mut Temporary =
                std_unique_ptr_Temporary__std_default_delete_Temporary__::release(LvalueRef::bind(
                    &raw mut (*other),
                ));
            let _arg1: *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ :: __assign_8_struct_Temporary_ptr_struct_std_default_delete_struct_Temporary__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Nested) {
        std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Nested__std_default_delete_Nested__ {
    data_: std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_,
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Nested {
        let this = (this.as_ptr() as *const std_unique_ptr_Nested__std_default_delete_Nested__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Nested__std_default_delete_Nested__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Nested__std_default_delete_Nested__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Nested = (*this).data_.pointer_;
                std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { data_ : std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ , }
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__ > { let this = (this.as_ptr() as *const std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ ); return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ ) ) ;
} }
impl Destructible for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ :: __destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Noncopy) {
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    data_: std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_,
}
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Noncopy__std_default_delete_Noncopy__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Noncopy {
        let this = (this.as_ptr() as *const std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Noncopy {
        let this = (this.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        let mut p: *mut Noncopy = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Noncopy = (*this).data_.pointer_;
                std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_11(
    __return: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
) {
    std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_3_1(__return, {
        let __p: *mut Temporary = Box::leak(Box::new(<Temporary>::zero_init()));
        Temporary::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_12(__return: *mut std_unique_ptr_Nested__std_default_delete_Nested__) {
    std_unique_ptr_Nested__std_default_delete_Nested__::constructor_3_1(__return, {
        let __p: *mut Nested = Box::leak(Box::new(<Nested>::zero_init()));
        Nested::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_13(
    __return: *mut std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____,
    args: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
) {
    let args = (args.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
    std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::constructor_3_1(__return, { let __p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__  = Box::leak(Box::new(<std_unique_ptr_Temporary__std_default_delete_Temporary__ >::zero_init())); std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(__p, RvalueRef::bind(args )) ;
__p } ) ;
    return;
}
pub unsafe fn make_unique_14(__return: *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__) {
    std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_3_1(
        __return,
        (Box::leak(Box::<Noncopy>::new(<Noncopy>::default())) as *mut Noncopy),
    );
    return;
}
pub static mut made_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut visits_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn receiver_17(
    m: LvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
) -> LvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___> {
    let m = (m.as_ptr()
        as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_16)).prefix_inc();
    return LvalueRef::bind(m);
}
pub unsafe fn place_18(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = (n.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_16)).prefix_inc();
    return LvalueRef::bind(n);
}
pub static mut temporary_calls_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Temporary {
    pub n: i32,
    pub data: [i32; 2],
}
impl Temporary {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(5);
        (&raw mut (*this).data).write([6, 7]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_19)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Nested {
    pub inner: Temporary,
}
impl Nested {
    pub unsafe fn constructor_1(this: *mut Self) {
        Temporary::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_temporary_20() -> Temporary {
    return {
        let mut __v: Temporary = ZeroInitialization::zero_init();
        Temporary::constructor_1(&raw mut __v);
        __v
    };
}
pub unsafe fn make_nested_21() -> Nested {
    return {
        let mut __v: Nested = ZeroInitialization::zero_init();
        Nested::constructor_1(&raw mut __v);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub ptr: std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_unique_11(&raw mut (*this).ptr);
    }
    pub unsafe fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *mut Owner);
        return LvalueRef::bind(
            &(*std_unique_ptr_Temporary__std_default_delete_Temporary__::operator_arrow(
                LvalueRef::bind(&raw const (*this).ptr),
            ))
            .n,
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(
            &raw mut (*this).ptr,
            RvalueRef::bind(&mut (*_a0).ptr),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Noncopy {
    pub n: i32,
}
impl Noncopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        unsafe { Noncopy { n: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Held {
    pub ptr: *const i32,
}
impl Held {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, n: LvalueRef<Const<i32>>) {
        let n = (n.as_ptr() as *const i32);
        (&raw mut (*this).ptr).write((n));
    }
    pub unsafe fn constructor_3(this: *mut Self, n: *const [i32; 2], mut _a1: i32) {
        (&raw mut (*this).ptr).write((*n).as_ptr());
    }
}
impl Default for Held {
    fn default() -> Self {
        unsafe {
            Held {
                ptr: std::ptr::null(),
            }
        }
    }
}
pub static mut global_values_22: std::cell::LazyCell<
    std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ = {
            let mut __v: std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ =
                ZeroInitialization::zero_init();
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(&raw mut __v) ;
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut global_values_22),
            ))
        });
        __static
    }
});
pub static mut global_key_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut conditional_key_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut owned_key_25: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut global_a_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_b_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_choose_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut global_temporary_29: std::cell::LazyCell<(
    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_8: Temporary = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_22)) ) , &raw mut __v , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_23)) ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_8 = make_temporary_20 ( ) ) ) ) . n ) , ) ;
            __v
        }
    }
});
pub static mut global_conditional_30: std::cell::LazyCell<(
    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ) = ZeroInitialization::zero_init();
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_22)) ) , &raw mut __v , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_24)) ) , LvalueRef ::bind ( if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_28)) { ( & mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_26)) .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_27)) .prefix_inc() ) as *mut i32 ) } ) , ) ;
        __v
    }
});
pub static mut global_owned_31: std::cell::LazyCell<(
    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_9: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_22)) ) , &raw mut __v , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_25)) ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_9, make_unique_11 ( &raw mut __tmp_9 , ) ) ) ) ) , ) ) . n ) , ) ;
            __v
        }
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_29)).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut global_temporary_29
                    ))
                    .0
                ),
            ))
            .1) == (5)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_31)).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_31)).0
                ),
            ))
            .1) == (5)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_30)).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut global_conditional_30
                    ))
                    .0
                ),
            ))
            .1) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_26)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_27)) == (1)))
    );
    object!(
        m,
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::constructor_1(
        )
    );
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_10 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut counter ) , RvalueRef ::bind ( & mut __tmp_10 ) , )
            });
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) = 0;
    object!(
        hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |hit| {
            temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
            ({
                let __object = &raw mut ( * ((receiver_17 ( LvalueRef ::bind ( & mut m ) , ) ).as_ptr() as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ ) ) ;
                temporary!(__tmp_11 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(__object) , hit , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * ( * ((place_18 ( LvalueRef ::bind ( & mut counter ) , ) ).as_ptr() as *mut i32 ) ) .prefix_inc() ) ) , RvalueRef ::bind ( & mut __tmp_11 ) , )
            })
        }
    );
    assert!(
        (((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_16)) == (2))
            && (!((hit).1)))
    );
    key.prefix_inc();
    object!(
        inserted,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |inserted| {
            temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_12 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , inserted , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * counter .prefix_inc() ) ) , RvalueRef ::bind ( & mut __tmp_12 ) , )
            })
        }
    );
    assert!(
        (((counter) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (1))
            && ((inserted).1))
    );
    object!(
        assigned,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |assigned| {
            temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_13 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , assigned , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 9  }, (& mut counter  as *mut i32)) { (__tmp_15, __tmp_14) => { __tmp_14.write(__tmp_15); __tmp_14 } } ) , RvalueRef ::bind ( & mut __tmp_13 ) , )
            })
        }
    );
    assert!(
        (((counter) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (1))
            && (!((assigned).1)))
    );
    key.prefix_inc();
    object!(
        compound,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |compound| {
            temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_16 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , compound , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 4  }, (& mut counter  as *mut i32)) { (__tmp_18, __tmp_17) => { __tmp_17.write((*__tmp_17) + __tmp_18 ); __tmp_17 } } ) , RvalueRef ::bind ( & mut __tmp_16 ) , )
            })
        }
    );
    assert!(
        (((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (2))
            && ((compound).1))
    );
    assert!(
        ((((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
            LvalueRef::bind(&raw const (inserted).0),
        ))
        .1
        .value)
            == (7))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                LvalueRef::bind(&raw const (compound).0),
            ))
            .1
            .value) == (15)))
    );
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_19 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * array [ ( index .postfix_inc() ) as usize ] .prefix_inc() ) ) , RvalueRef ::bind ( & mut __tmp_19 ) , )
            });
        }
    };
    assert!(
        (((index) == (1))
            && ((array[(0) as usize]) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_20 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 5  }, (& mut array [ ( index .postfix_inc() ) as usize ]  as *mut i32)) { (__tmp_22, __tmp_21) => { __tmp_21.write(__tmp_22); __tmp_21 } } ) , RvalueRef ::bind ( & mut __tmp_20 ) , )
            });
        }
    };
    assert!(
        (((index) == (2))
            && ((array[(1) as usize]) == (8))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (4)))
    );
    {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_23 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ ( ( counter ) + ( 1 ) )  }, (& mut counter  as *mut i32)) { (__tmp_25, __tmp_24) => { __tmp_24.write(__tmp_25); __tmp_24 } } ) , RvalueRef ::bind ( & mut __tmp_23 ) , )
            });
        }
    };
    assert!(
        (((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (4)))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_26 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( if choose { ( & mut ( * a .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * b .prefix_inc() ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_26 ) , )
            });
        }
    };
    assert!(
        (((a) == (0))
            && ((b) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (4)))
    );
    choose = true;
    {
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_27 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( if choose { ( & mut ( * a .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * b .prefix_inc() ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_27 ) , )
            });
        }
    };
    assert!(
        (((a) == (1))
            && ((b) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (4)))
    );
    {
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_28 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * ({ counter .postfix_inc() ; & mut counter  }) ) ) , RvalueRef ::bind ( & mut __tmp_28 ) , )
            });
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_15)) == (4)))
    );
    object!(unsigned_map, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_1());
    let mut n: u32 = !0_u32;
    object!(
        wrapped,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool
        )),
        |wrapped| {
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: try_emplace_8_unsigned_int_ref ( LvalueRef::bind(&raw mut unsigned_map ) , wrapped , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 1_u32  }, (& mut n  as *mut u32)) { (__tmp_30, __tmp_29) => { __tmp_29.write((*__tmp_29) . wrapping_add ( __tmp_30 ) ); __tmp_29 } } ) , )
        }
    );
    assert!((( ( ( n ) == ( 0_u32 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (wrapped ).0 ) , ) ) ).1 ) == ( 0_u32 ) ) ) ));
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    object!(
        narrowed,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool
        )),
        |narrowed| {
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: try_emplace_8_unsigned_char_ref ( LvalueRef::bind(&raw mut unsigned_map ) , narrowed , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 2  }, (& mut bytes [ ( index .postfix_inc() ) as usize ]  as *mut u8)) { (__tmp_32, __tmp_31) => { __tmp_31.write(( ( (*__tmp_31) as i32 ) + __tmp_32 ) as u8 ); __tmp_31 } } ) , )
        }
    );
    assert!((( ( ( index ) == ( 1 ) ) ) && ( ( ( ( bytes [ ( 0 ) as usize ] as i32 ) ) == ( 1 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (narrowed ).0 ) , ) ) ).1 ) == ( 1_u32 ) ) ) ));
    object!(
        changed,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    (*((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::operator_index_3(
        LvalueRef::bind(&raw mut changed),
        LvalueRef::bind(&key),
    ))
    .as_ptr() as *mut i32)) = 10;
    let mut effects: i32 = 0;
    object!(
        erased,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |erased| ({
            let _key: *const i32 = &key;
            let _args: *mut i32 = &mut (*({
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_43 ( LvalueRef::bind(&raw mut changed . __base ) , LvalueRef ::bind ( & key ) , ) ;
                {
                    let __tmp_33 = &mut effects;
                    (*__tmp_33).prefix_inc();
                    __tmp_33
                }
            }));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut changed ) , erased , LvalueRef ::bind ( _key ) , LvalueRef ::bind ( _args ) , )
        })
    );
    assert!(
        (((effects) == (1))
            && ((erased).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const (erased).0),
            ))
            .1) == (1)))
    );
    object!(
        updated,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |updated| ({
            let _key: *const i32 = &key;
            let _args: *mut i32 = &mut (*({
                ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut changed ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) .prefix_inc() ;
                {
                    let __tmp_34 = &mut effects;
                    (*__tmp_34).prefix_inc();
                    __tmp_34
                }
            }));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut changed ) , updated , LvalueRef ::bind ( _key ) , LvalueRef ::bind ( _args ) , )
        })
    );
    assert!(
        (((effects) == (2))
            && (!((updated).1))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const (updated).0),
            ))
            .1) == (2)))
    );
    object!(pointers, std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___::constructor_1());
    let mut p: *mut i32 = array.as_mut_ptr();
    object!(
        pointer,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
            bool
        )),
        |pointer| {
            std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ :: try_emplace_8_int_ptrref ( LvalueRef::bind(&raw mut pointers ) , pointer , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 1  }, (& mut p  as *mut *mut i32)) { (__tmp_36, __tmp_35) => { __tmp_35.write(((*__tmp_35)).offset((__tmp_36 as isize))); __tmp_35 } } ) , )
        }
    );
    assert!((( ( ( p ) == ( array .as_mut_ptr() . offset ( ( 1 ) as isize ) ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ :: operator_arrow ( LvalueRef::bind(&raw const (pointer ).0 ) , ) ) ).1 ) == ( p ) ) ) ));
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = 42 ;
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                object!(
                    r0,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r0| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r0 , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , RvalueRef ::bind ( & mut ( * moved .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r1,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r1| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , r1 , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , LvalueRef ::bind ( & mut ( * forwarded .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r2,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r2| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r2 , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , RvalueRef ::bind ( & mut ( * xvalue .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r3,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r3| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , r3 , LvalueRef ::bind ( & keys [ ( 3 ) as usize ] ) , LvalueRef ::bind ( & mut ( * lvalue .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r4,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r4| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r4 , LvalueRef ::bind ( & keys [ ( 4 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (match ({ 5  }, (& mut assigned  as *mut i32)) { (__tmp_38, __tmp_37) => { __tmp_37.write(__tmp_38); __tmp_37 } } ) ) ) , )
                    }
                );
                object!(
                    r5,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r5| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r5 , LvalueRef ::bind ( & keys [ ( 5 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (match ({ 1  }, (& mut nested  as *mut i32)) { (__tmp_40, __tmp_39) => { __tmp_39.write((*__tmp_39) + __tmp_40 ); __tmp_39 } } ) ) ) , )
                    }
                );
                assert!(
                    (((moved) == (1))
                        && ((forwarded) == (1))
                        && ((xvalue) == (1))
                        && ((lvalue) == (1))
                        && ((assigned) == (5))
                        && ((nested) == (1)))
                );
                assert!(
                    (((((r0).1) as i32) == (!(hit != 0) as i32))
                        && ((((r1).1) as i32) == (!(hit != 0) as i32))
                        && ((((r2).1) as i32) == (!(hit != 0) as i32))
                        && ((((r3).1) as i32) == (!(hit != 0) as i32))
                        && ((((r4).1) as i32) == (!(hit != 0) as i32))
                        && ((((r5).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!((( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) ) == ( ( if ( hit != 0 ) { 42 } else { if ( ( k ) == ( 4 ) ) { 5 } else { 1 } } ) ) ) ));
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(selected, std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::constructor_1());
                            let keys: [i32; 3] = [0, 1, 2];
                            if (hit != 0) {
                                {
                                    let mut __begin4: *const i32 = keys.as_ptr();
                                    let mut __end4: *const i32 =
                                        keys.as_ptr().offset((3_i64) as isize);
                                    'loop_: for _ in Iterator::new(
                                        (&mut __begin4).bind_lvalue(),
                                        (&mut __end4).bind_lvalue_const(),
                                    ) {
                                        let mut k: i32 = (*__begin4);
                                        ( * ((std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: operator_index_3 ( LvalueRef::bind(&raw mut selected ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut Item ) ) . value = 42 ;
                                    }
                                }
                            }
                            let mut a: i32 = 0;
                            let mut b: i32 = 0;
                            let mut c: i32 = 0;
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            let mut f: i32 = 0;
                            object!(
                                prefix,
                                ((
                                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                                    bool
                                )),
                                |prefix| {
                                    temporary!(__tmp_41: i32 = ZeroInitialization::zero_init());
                                    ({
                                        temporary!(__tmp_41 = 2);
                                        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut selected ) , prefix , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( * a .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * b .prefix_inc() ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_41 ) , )
                                    })
                                }
                            );
                            object!(
                                assignment,
                                ((
                                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                                    bool
                                )),
                                |assignment| {
                                    temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
                                    ({
                                        temporary!(__tmp_42 = 2);
                                        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut selected ) , assignment , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( ( * (match ({ 5  }, (& mut c  as *mut i32)) { (__tmp_44, __tmp_43) => { __tmp_43.write(__tmp_44); __tmp_43 } } ) ) ) as *mut i32 ) } else { ( & mut ( ( * (match ({ 6  }, (& mut d  as *mut i32)) { (__tmp_46, __tmp_45) => { __tmp_45.write(__tmp_46); __tmp_45 } } ) ) ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_42 ) , )
                                    })
                                }
                            );
                            object!(
                                compound,
                                ((
                                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                                    bool
                                )),
                                |compound| {
                                    temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
                                    ({
                                        temporary!(__tmp_47 = 2);
                                        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut selected ) , compound , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( ( * (match ({ 1  }, (& mut e  as *mut i32)) { (__tmp_49, __tmp_48) => { __tmp_48.write((*__tmp_48) + __tmp_49 ); __tmp_48 } } ) ) ) as *mut i32 ) } else { ( & mut ( ( * (match ({ 2  }, (& mut f  as *mut i32)) { (__tmp_51, __tmp_50) => { __tmp_50.write((*__tmp_50) + __tmp_51 ); __tmp_50 } } ) ) ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_47 ) , )
                                    })
                                }
                            );
                            assert!(
                                (((a)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((b)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 1 } else { 3 })
                                        })))
                            );
                            assert!(
                                (((c)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 5 } else { 7 })
                                    } else {
                                        0
                                    }))
                                    && ((d)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 6 } else { 8 })
                                        })))
                            );
                            assert!(
                                (((e)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((f)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 2 } else { 4 })
                                        })))
                            );
                            assert!(
                                (((((prefix).1) as i32) == (!(hit != 0) as i32))
                                    && ((((assignment).1) as i32) == (!(hit != 0) as i32))
                                    && ((((compound).1) as i32) == (!(hit != 0) as i32)))
                            );
                            assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(&raw const (prefix ).0 ) , ) ) ).1 . value ) == ( ( if ( hit != 0 ) { 42 } else { 3 } ) ) ) ));
                            assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(&raw const (assignment ).0 ) , ) ) ).1 . value ) == ( ( if ( hit != 0 ) { 42 } else { if ( choose != 0 ) { 7 } else { 8 } } ) ) ) ));
                            assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(&raw const (compound ).0 ) , ) ) ).1 . value ) == ( ( if ( hit != 0 ) { 42 } else { if ( choose != 0 ) { 3 } else { 4 } } ) ) ) ));
                        }
                        choose.prefix_inc();
                    }
                }
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: [i32; 3] = [0, 1, 2];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((3_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = 42 ;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_19));
                let mut index: i32 = 0;
                object!(
                    member,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |member| {
                        temporary!(__tmp_52: Temporary = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , member , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_52 = make_temporary_20 ( ) ) ) ) . n ) , )
                    }
                );
                object!(
                    nested,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |nested| {
                        temporary!(__tmp_53: Nested = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , nested , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_53 = make_nested_21 ( ) ) ) ) . inner . n ) , )
                    }
                );
                object!(
                    element,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |element| {
                        temporary!(__tmp_54: Temporary = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , element , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_54 = make_temporary_20 ( ) ) ) ) . data [ ( index .postfix_inc() ) as usize ] ) , )
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_19))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((member).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                );
                assert!((( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (member ).0 ) , ) ) ).1 ) == ( ( if ( hit != 0 ) { 42 } else { 5 } ) ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (nested ).0 ) , ) ) ).1 ) == ( ( if ( hit != 0 ) { 42 } else { 5 } ) ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (element ).0 ) , ) ) ).1 ) == ( ( if ( hit != 0 ) { 42 } else { 6 } ) ) ) ) ));
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(references, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                    std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ordinary ) , ) ;
                                };
                            }
                            before = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut temporary_calls_19,
                            ));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_55: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut ( * if ( choose != 0 ) { (& mut make_nested_21 ( ) . inner . n  as *mut i32 ) } else { (& mut ( * (temporary!(__tmp_55 = make_temporary_20 ( ) ) ) ) . data [ ( index .postfix_inc() ) as usize ]  as *mut i32 ) } ) ) , ) ;
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut references ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr )
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_19
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(arrays, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    temporary!(__tmp_56: i32 = ZeroInitialization::zero_init());
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        ({
                                            temporary!(__tmp_56 = 0);
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8_const_int__ref_arr2arr_int ( LvalueRef::bind(&raw mut arrays ) , &raw mut __v , LvalueRef ::bind ( & key ) , & ordinary_array , RvalueRef ::bind ( & mut __tmp_56 ) , )
                                        });
                                    }
                                };
                            }
                            before = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut temporary_calls_19,
                            ));
                            {
                                temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
                                temporary!(__tmp_58: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        ({
                                            temporary!(__tmp_57 = 0);
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8_intarr2arr_int ( LvalueRef::bind(&raw mut arrays ) , &raw mut __v , LvalueRef ::bind ( & key ) , & mut ( * if ( choose != 0 ) { (& mut make_nested_21 ( ) . inner . data  as *mut [ i32 ; 2] ) } else { (& mut (*temporary!(__tmp_58 = make_temporary_20 ( ) ) ) . data  as *mut [ i32 ; 2] ) } ) , RvalueRef ::bind ( & mut __tmp_57 ) , )
                                        });
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut arrays ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr . offset ( ( 1 ) as isize ) )
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_19
                                )) == ((before) + (1)))
                                    && ((value) == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = 42 ;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_19));
                let mut index: i32 = 0;
                object!(
                    arrow,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |arrow| {
                        temporary!(__tmp_59: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , arrow , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_59, make_unique_11 ( &raw mut __tmp_59 , ) ) ) ) ) , ) ) . n ) , )
                    }
                );
                object!(
                    nested,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |nested| {
                        temporary!(__tmp_60: std_unique_ptr_Nested__std_default_delete_Nested__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , nested , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Nested__std_default_delete_Nested__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_60, make_unique_12 ( &raw mut __tmp_60 , ) ) ) ) ) , ) ) . inner . n ) , )
                    }
                );
                object!(
                    element,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |element| {
                        temporary!(__tmp_61: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , element , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_61, make_unique_11 ( &raw mut __tmp_61 , ) ) ) ) ) , ) ) . data [ ( index .postfix_inc() ) as usize ] ) , )
                    }
                );
                object!(
                    get,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |get| {
                        temporary!(__tmp_62: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , get , LvalueRef ::bind ( & keys [ ( 3 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: get ( LvalueRef::bind(& ( * (temporary!(__tmp_62, make_unique_11 ( &raw mut __tmp_62 , ) ) ) ) ) , ) ) . n ) , )
                    }
                );
                object!(
                    deref,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |deref| {
                        temporary!(__tmp_63: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , deref , LvalueRef ::bind ( & keys [ ( 4 ) as usize ] ) , LvalueRef ::bind ( & mut ( ( * ((std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_63, make_unique_11 ( &raw mut __tmp_63 , ) ) ) ) ) , ) ).as_ptr() as *mut Temporary ) ) ) . n ) , )
                    }
                );
                object!(
                    indirect,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |indirect| {
                        temporary!(__tmp_65: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        temporary!(__tmp_64: std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , indirect , LvalueRef ::bind ( & keys [ ( 5 ) as usize ] ) , LvalueRef ::bind ( & mut ( ( * ((std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_64, ( { temporary!(__tmp_65, make_unique_11 ( &raw mut __tmp_65 , ) ); make_unique_13 ( &raw mut __tmp_64 , RvalueRef ::bind ( & mut __tmp_65 ) , ) } ) ) ) ) ) , ) ).as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ ) ) ) , ) ).as_ptr() as *mut Temporary ) ) ) . n ) , )
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_19))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((arrow).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32))
                        && ((((element).1) as i32) == (!(hit != 0) as i32))
                        && ((((get).1) as i32) == (!(hit != 0) as i32))
                        && ((((deref).1) as i32) == (!(hit != 0) as i32))
                        && ((((indirect).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!((( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) ) == ( ( if ( hit != 0 ) { 42 } else { if ( ( k ) == ( 2 ) ) { 6 } else { 5 } } ) ) ) ));
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(references, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                    std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ordinary ) , ) ;
                                };
                            }
                            before = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut temporary_calls_19,
                            ));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_66: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                                temporary!(__tmp_67: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8_int_ref ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_66, make_unique_11 ( &raw mut __tmp_66 , ) ) ) ) ) , ) ) . n as *mut i32 ) } else { ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_67, make_unique_11 ( &raw mut __tmp_67 , ) ) ) ) ) , ) ) . data [ ( index .postfix_inc() ) as usize ] as *mut i32 ) } ) , ) ;
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut references ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr )
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_19
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(owners, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            {
                                temporary!(__tmp_68: Owner = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: try_emplace_8_const_int_ref ( LvalueRef::bind(&raw mut owners ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( ((Owner :: value ( LvalueRef::bind(&mut ( * (temporary!(__tmp_68, Owner::constructor_1(&raw mut __tmp_68) ) ) ) ) , ) ).as_ptr() as *const i32 ) ) , ) ;
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut owners ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr )
                                }
                            };
                            assert!(((value) == (5)));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    object!(move_only, std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::constructor_1());
    object!(move_new, ((std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) ), |move_new| { temporary!(__tmp_69: std_unique_ptr_Noncopy__std_default_delete_Noncopy__ = ZeroInitialization::zero_init());temporary!(__tmp_70: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_69, make_unique_14 ( &raw mut __tmp_69 , ) ); temporary!(__tmp_70 = 7 ); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ :: try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(&raw mut move_only ) , move_new , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_69 ) , RvalueRef ::bind ( & mut __tmp_70 ) , ) } )  });
    object!(move_hit, ((std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) ), |move_hit| { temporary!(__tmp_71: std_unique_ptr_Noncopy__std_default_delete_Noncopy__ = ZeroInitialization::zero_init());temporary!(__tmp_72: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_71, make_unique_14 ( &raw mut __tmp_71 , ) ); temporary!(__tmp_72 = 9 ); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ :: try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(&raw mut move_only ) , move_hit , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_71 ) , RvalueRef ::bind ( & mut __tmp_72 ) , ) } )  });
    assert!((((move_new).1) && (!((move_hit).1))));
    assert!((( ( ( ( * std_unique_ptr_Noncopy__std_default_delete_Noncopy__ :: operator_arrow ( LvalueRef::bind(&raw const ((( * std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_arrow ( LvalueRef::bind(&raw const (move_new ).0 ) , ) ) ).1 ).0 ) , ) ) . n ) == ( 5 ) ) ) && ( ( ( ((( * std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_arrow ( LvalueRef::bind(&raw const (move_hit ).0 ) , ) ) ).1 ).1 ) == ( 7 ) ) ) ));
    object!(strings, std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1());
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"value".as_ptr()),
        (0..)
            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        let mut __v: (
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            bool,
        ) = ZeroInitialization::zero_init();
        std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ :: try_emplace_8_const_char__ref_arr9arr ( LvalueRef::bind(&raw mut strings ) , &raw mut __v , LvalueRef ::bind ( & key ) , & std::mem::transmute(*b"original\0") , ) ;
    };
    object!(
        string_hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            bool
        )),
        |string_hit| {
            std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ :: try_emplace_8_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut strings ) , string_hit , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut ( * ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_16)) .prefix_inc() ; & mut text  }) ) ) , )
        }
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_16)) == (3))
            && (!((string_hit).1))
            && ((text) == {
                std::slice::from_raw_parts(
                    (c"value".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
    );
    key.prefix_inc();
    object!(
        string_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            bool
        )),
        |string_new| {
            std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ :: try_emplace_8_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut strings ) , string_new , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut ( * ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_16)) .prefix_inc() ; & mut text  }) ) ) , )
        }
    );
    assert!((( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_16)) ) == ( 4 ) ) ) && ( (string_new ).1 ) && ( ((( * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(&raw const (string_new ).0 ) , ) ) ).1 ) == { std::slice::from_raw_parts((c"value" .as_ptr() ), (0..).take_while(|&i| *(c"value" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ));
    return 0;
}
pub unsafe fn pair_construct_0(
    __return: *mut (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
    first: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    second: RvalueRef<i32>,
) {
    let first = (first.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
    let second = (second.as_ptr() as *mut i32);
    {
        std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
            &raw mut (*__return).0,
            RvalueRef::bind(first),
        );
        (&raw mut (*__return).1).write((*second));
    };
    return;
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    type IndirectionResult = LvalueRef<(i32, Item)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Item)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Item))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    type IndirectionResult = LvalueRef<(i32, *mut i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, *mut i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, *mut i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    type IndirectionResult = LvalueRef<(i32, Held)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Held)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Held))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type IndirectionResult = LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(i32, Vec<libc::c_char>)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Vec<libc::c_char>)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Vec<libc::c_char>))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Held {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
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
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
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
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Held {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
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
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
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
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___true_::copy_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Nested__std_default_delete_Nested__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Nested__std_default_delete_Nested__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Noncopy__std_default_delete_Noncopy__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const made_15);
    std::cell::LazyCell::force(&*&raw const visits_16);
    std::cell::LazyCell::force(&*&raw const temporary_calls_19);
    std::cell::LazyCell::force(&*&raw const global_values_22);
    std::cell::LazyCell::force(&*&raw const global_key_23);
    std::cell::LazyCell::force(&*&raw const conditional_key_24);
    std::cell::LazyCell::force(&*&raw const owned_key_25);
    std::cell::LazyCell::force(&*&raw const global_a_26);
    std::cell::LazyCell::force(&*&raw const global_b_27);
    std::cell::LazyCell::force(&*&raw const global_choose_28);
    std::cell::LazyCell::force(&*&raw const global_temporary_29);
    std::cell::LazyCell::force(&*&raw const global_conditional_30);
    std::cell::LazyCell::force(&*&raw const global_owned_31);
}
