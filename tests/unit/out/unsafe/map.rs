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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__ { type DifferenceType = isize ; type ValueType = (i16, u32) ; type Pointer = *mut (i16, u32) ; type Reference = LvalueRef<(i16, u32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__ { type DifferenceType = isize ; type ValueType = (i16, u32) ; type Pointer = *const (i16, u32) ; type Reference = LvalueRef<Const<(i16, u32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__ { type DifferenceType = isize ; type ValueType = ((i32, i64), f64) ; type Pointer = *mut ((i32, i64), f64) ; type Reference = LvalueRef<((i32, i64), f64) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__ { type DifferenceType = isize ; type ValueType = ((i32, i64), f64) ; type Pointer = *const ((i32, i64), f64) ; type Reference = LvalueRef<Const<((i32, i64), f64) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *mut (i32, bool);
    type Reference = LvalueRef<(i32, bool)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *const (i32, bool);
    type Reference = LvalueRef<Const<(i32, bool)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *mut (i32, Point);
    type Reference = LvalueRef<(i32, Point)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *const (i32, Point);
    type Reference = LvalueRef<Const<(i32, Point)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__
{
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *mut (*mut i32, i32);
    type Reference = LvalueRef<(*mut i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__
{
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *const (*mut i32, i32);
    type Reference = LvalueRef<Const<(*mut i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *mut (i64, i32);
    type Reference = LvalueRef<(i64, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_long__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *const (i64, i32);
    type Reference = LvalueRef<Const<(i64, i32)>>;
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
pub struct std_less_short_ {
    __empty: u8,
}
impl std_less_short_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i16>>,
        b: LvalueRef<Const<i16>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_short_);
        let a = (a.as_ptr() as *const i16);
        let b = (b.as_ptr() as *const i16);
        return (((*a) as i32) < ((*b) as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_pair_int__long__ {
    __empty: u8,
}
impl std_less_std_pair_int__long__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, i64)>>,
        b: LvalueRef<Const<(i32, i64)>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_pair_int__long__);
        let a = (a.as_ptr() as *const (i32, i64));
        let b = (b.as_ptr() as *const (i32, i64));
        return LessThanComparable::is_less((a).bind_lvalue_const(), (b).bind_lvalue_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ptr_ {
    __empty: u8,
}
impl std_less_int_ptr_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<*mut i32>>,
        b: LvalueRef<Const<*mut i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_ptr_);
        let a = (a.as_ptr() as *const *mut i32);
        let b = (b.as_ptr() as *const *mut i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_long_ {
    __empty: u8,
}
impl std_less_long_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i64>>,
        b: LvalueRef<Const<i64>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_long_);
        let a = (a.as_ptr() as *const i64);
        let b = (b.as_ptr() as *const i64);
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
pub struct std___cpp2rust_key_of_map_short__unsigned_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_short__unsigned_int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i16, u32)>>) -> LvalueRef<Const<i16>> {
        let value = (value.as_ptr() as *const (i16, u32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_pair_int__long___double_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_pair_int__long___double_ {
    pub unsafe fn key(value: LvalueRef<Const<((i32, i64), f64)>>) -> LvalueRef<Const<(i32, i64)>> {
        let value = (value.as_ptr() as *const ((i32, i64), f64));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__bool_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__bool_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, bool)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, bool));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__Point_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__Point_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Point)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Point));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int_ptr__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int_ptr__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(*mut i32, i32)>>) -> LvalueRef<Const<*mut i32>> {
        let value = (value.as_ptr() as *const (*mut i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_long__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_long__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i64, i32)>>) -> LvalueRef<Const<i64>> {
        let value = (value.as_ptr() as *const (i64, i32));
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_long__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_long__int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { __node_ : std::ptr::null_mut() , } } } }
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
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { pub position : std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { position : <std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ >::default() , } } } }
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
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = (args_0.as_ptr() as *mut i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(((*args_0), (*args_1)));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_5(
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_7(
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
impl std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i16, u32)>>) {
        let args = (args.as_ptr() as *const (i16, u32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i16>,
    ) {
        let key = (key.as_ptr() as *mut i16);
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
pub struct std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i16, u32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<((i32, i64), f64)>>) {
        let args = (args.as_ptr() as *const ((i32, i64), f64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<(i32, i64)>>,
    ) {
        let key = (key.as_ptr() as *const (i32, i64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            Constructor::construct(
                (&raw mut (*&raw mut (*this).value).0),
                ((key).bind_lvalue_const(),),
            );
            (&raw mut (*&raw mut (*this).value).1).write(0_f64);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: ((i32, i64), f64),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, bool)>>) {
        let args = (args.as_ptr() as *const (i32, bool));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(false);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, bool),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__bool__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__bool__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, Point)>>) {
        let args = (args.as_ptr() as *const (i32, Point));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Point::constructor_2(&raw mut (*&raw mut (*this).value).1, (*args_2), (*args_3));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(<Point>::default());
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<i32>,
        args: RvalueRef<Point>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut Point);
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
pub struct std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Point),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Point__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__Point__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__)
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(*mut i32, i32)>>) {
        let args = (args.as_ptr() as *const (*mut i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<*mut i32>>,
    ) {
        let key = (key.as_ptr() as *const *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<*mut i32>,
    ) {
        let key = (key.as_ptr() as *mut *mut i32);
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
pub struct std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (*mut i32, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i64, i32)>>) {
        let args = (args.as_ptr() as *const (i64, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i64>,
    ) {
        let key = (key.as_ptr() as *mut i64);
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
pub struct std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i64, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_long__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_long__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_long__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_long__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__)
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
pub unsafe fn __cpp2rust_tree_is_black_6(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_7(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_0(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_1(link);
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
        __cpp2rust_tree_replace_2(header, link, child);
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
            __cpp2rust_tree_replace_2(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_2(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_6((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_3(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_6(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_6(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_6(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_4(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_3(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_4(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_6(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_6(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_6(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_3(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_4(header, parent);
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
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_previous_1((*this).__link_);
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
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i16, u32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i16, u32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
            .value as *mut (i16, u32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (i16, u32);
    type Pointer = *mut (i16, u32);
    type Reference = LvalueRef<(i16, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i16, u32)>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (i16, u32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
            .value as *mut (i16, u32))
            .cast_const();
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (i16, u32);
    type Pointer = *const (i16, u32);
    type Reference = LvalueRef<Const<(i16, u32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<((i32, i64), f64)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut ((i32, i64), f64) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__))
            .value as *mut ((i32, i64), f64));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type DifferenceType = isize;
    type ValueType = ((i32, i64), f64);
    type Pointer = *mut ((i32, i64), f64);
    type Reference = LvalueRef<((i32, i64), f64)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_
{
    type DifferenceType = isize;
    type ValueType = ((i32, i64), f64);
    type Pointer = *const ((i32, i64), f64);
    type Reference = LvalueRef<Const<((i32, i64), f64)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, bool)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__bool__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, bool) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__bool__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__))
            .value as *mut (i32, bool));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *mut (i32, bool);
    type Reference = LvalueRef<(i32, bool)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *const (i32, bool);
    type Reference = LvalueRef<Const<(i32, bool)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Point)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Point__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Point) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Point__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__))
            .value as *mut (i32, Point));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *mut (i32, Point);
    type Reference = LvalueRef<(i32, Point)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *const (i32, Point);
    type Reference = LvalueRef<Const<(i32, Point)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(*mut i32, i32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (*mut i32, i32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__))
            .value as *mut (*mut i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *mut (*mut i32, i32);
    type Reference = LvalueRef<(*mut i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *const (*mut i32, i32);
    type Reference = LvalueRef<Const<(*mut i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i64, i32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_long__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i64, i32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_long__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__))
            .value as *mut (i64, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_0((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *mut (i64, i32);
    type Reference = LvalueRef<(i64, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *const (i64, i32);
    type Reference = LvalueRef<Const<(i64, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_8(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_11(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_12(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_13(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_14(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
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
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_41 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_0 ( position . __link_ , ) ;
;
;
{ let __p = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_42 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); if { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(this ) , ) ); operator_eq_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & last ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ); operator_eq_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; operator_ne_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __tmp_2, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_41 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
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
} pub unsafe fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __find_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_55 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_57 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); __cpp2rust_tree_erase_7 ( ( * this ) . header_ , link , ) ;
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
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
{ let __p = node ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); { return { temporary!(__tmp_4: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_4, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_4 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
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
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value )) ;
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
} pub unsafe fn emplace_39_struct_std_pair_int__int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , args: RvalueRef<(i32, i32) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this ) , __return , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(__p, RvalueRef::bind(args )) ;
__p } , ) ;
return ;
;
} pub unsafe fn emplace_hint_40_int_int ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this ) , hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(__p, RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
__p } , ) ;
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
} unsafe fn __find_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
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
pub struct std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_short_,
}
impl std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_short_ >::default() ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_41 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_0 ( position . __link_ , ) ;
;
;
{ let __p = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_42 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); if { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = & first ; temporary!(__tmp_5 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: begin_13 ( LvalueRef::bind(this ) , ) ); operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = & last ; temporary!(__tmp_6 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(this ) , ) ); operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_6 ) , ) } ) ) } { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = & first ; operator_ne_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_7, std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __tmp_7, LvalueRef::bind(temporary!(__tmp_8 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_43 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_) ), |range| std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: equal_range_57 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_42 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __find_73_short ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __lower_bound_71_short ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_55 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __upper_bound_72_short ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_57 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_) , key: LvalueRef<Const<i16 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); __return .write ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: upper_bound_55 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); __cpp2rust_tree_erase_7 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i16 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) ) . value ) , ) ).as_ptr() as *const i16 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i16 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_72_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_73_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let key = (key.as_ptr() as *const i16 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __lower_bound_71_short ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >, ) -> LvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_pair_int__long__,
}
impl std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_pair_int__long__ >::default() ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<(i32, i64) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); let key = (key.as_ptr() as *const (i32, i64) ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __lower_bound_71_struct_std_pair_int__long_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<(i32, i64) >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ ) ) . value ) , ) ).as_ptr() as *const (i32, i64) ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i64) >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); let key = (key.as_ptr() as *const (i32, i64) ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i64) ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_struct_std_pair_int__long_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i64) >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); let key = (key.as_ptr() as *const (i32, i64) ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__bool__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__bool__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__bool__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__bool__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__bool__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__bool__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__bool__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Point__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Point__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Point__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Point__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Point__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_ptr_,
}
impl std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ptr_ >::default() ); std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<*mut i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); let key = (key.as_ptr() as *const *mut i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __lower_bound_71_int_ptr ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<*mut i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ ) ) . value ) , ) ).as_ptr() as *const *mut i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<*mut i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); let key = (key.as_ptr() as *const *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const *mut i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_int_ptr ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<*mut i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); let key = (key.as_ptr() as *const *mut i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_long_,
}
impl std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_long_ >::default() ); std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i64 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); let key = (key.as_ptr() as *const i64 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __lower_bound_71_long ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i64 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_long__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_long__int__ ) ) . value ) , ) ).as_ptr() as *const i64 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i64 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); let key = (key.as_ptr() as *const i64 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_1 ( parent , ) ;
} return if std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_long__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i64 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_5 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_long__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_long__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_long__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_long__int__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_long__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_long__int__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_long ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i64 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); let key = (key.as_ptr() as *const i64 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >, ) -> LvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_9, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_9 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_10: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_10, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_10 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn at_5(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
                    &position;
                temporary!(__tmp_11 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
            })
        } {
            std::process::abort();
        }
        return LvalueRef::bind(
            &mut (*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const position),
            ))
            .1,
        );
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
    pub unsafe fn emplace_7_int_int_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _key: *mut i32 = key;
            let _args: *mut i32 = value;
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , )
        });
        return;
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
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_5(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_6(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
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
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_7(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_short__unsigned_int__value_compare {
    compare_: std_less_short_,
}
impl std_map_short__unsigned_int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { pub __base : std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ , }
impl Upcast<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_> for std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { unsafe fn upcast(__p: *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ) -> *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ) } }
impl Downcast<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___> for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ ) -> *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___  { (derived_ptr!(__p, std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___, __base) as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ) } }
impl std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i16 >, ) -> LvalueRef<u32 > { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *mut i16 ); return LvalueRef ::bind ( { temporary!(__tmp_12: (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_12, std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_12 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> LvalueRef<u32 > { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *const i16 ); let mut position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & position ; temporary!(__tmp_13 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_13 ) , ) } ) } { std::process::abort() ;
} return LvalueRef ::bind ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , ) ) ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) , key: RvalueRef<i16 >, ) { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *mut i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: __try_emplace_12_short ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_short ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) , key: RvalueRef<i16 >, ) { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *mut i16 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_pair_int__long___double__value_compare {
    compare_: std_less_std_pair_int__long__,
}
impl std_map_std_pair_int__long___double__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { pub __base : std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ , }
impl Upcast<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_> for std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { unsafe fn upcast(__p: *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ) -> *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ) } }
impl Downcast<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___> for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ ) -> *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___  { (derived_ptr!(__p, std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___, __base) as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ) } }
impl std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<(i32, i64) >>, ) -> LvalueRef<f64 > { let this = (this.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); let key = (key.as_ptr() as *const (i32, i64) ); return LvalueRef ::bind ( { temporary!(__tmp_14: (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_14, std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_14 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) , key: LvalueRef<Const<(i32, i64) >>, ) { let this = (this.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); let key = (key.as_ptr() as *const (i32, i64) ); std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: __try_emplace_12_const_struct_std_pair_int__long__ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_struct_std_pair_int__long__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) , key: LvalueRef<Const<(i32, i64) >>, ) { let this = (this.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); let key = (key.as_ptr() as *const (i32, i64) ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__bool__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__bool__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_> for std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ { unsafe fn upcast(__p: *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ) } }
impl Downcast<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___> for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ ) -> *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___  { (derived_ptr!(__p, std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___, __base) as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ ) } }
impl std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<bool> {
        let this = (this.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_15: (std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_15, std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_15 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__bool__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__bool__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__Point__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Point__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_> for std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ { unsafe fn upcast(__p: *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ) } }
impl Downcast<std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___> for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ ) -> *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___  { (derived_ptr!(__p, std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___, __base) as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ ) } }
impl std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<Point> {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_16: (std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_16, std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_16 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ );
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn emplace_7_int_ref_struct_Point_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<i32>,
        value: RvalueRef<Point>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut Point);
        std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: __try_emplace_12_int_ref_struct_Point ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        ({
            let _args_1: *mut i32 = args_1;
            let _args_2: *mut i32 = args_2;
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: __try_emplace_12_const_int_ref_int_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , )
        });
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: __try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_ref_struct_Point(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<i32>,
        args: RvalueRef<Point>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut Point);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_4(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int_ptr__int__value_compare {
    compare_: std_less_int_ptr_,
}
impl std_map_int_ptr__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ { pub __base : std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ , }
impl Upcast<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_> for std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ { unsafe fn upcast(__p: *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ ) -> *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ) } }
impl Downcast<std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___> for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ ) -> *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___  { (derived_ptr!(__p, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___, __base) as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ ) } }
impl std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<*mut i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *const *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_17: (std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_17, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_17 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn operator_index_4(
        this: LvalueRef<Self>,
        key: RvalueRef<*mut i32>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *mut *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_18: (std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_18, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_18 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: LvalueRef<Const<*mut i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *const *mut i32);
        std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: __try_emplace_12_int_ptrconst_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: RvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *mut *mut i32);
        std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: __try_emplace_12_int_ptr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_ptrconst_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: LvalueRef<Const<*mut i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *const *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_ptr(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: RvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *mut *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_long__int__value_compare {
    compare_: std_less_long_,
}
impl std_map_long__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ { pub __base : std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ , }
impl Upcast<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_> for std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ { unsafe fn upcast(__p: *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ ) -> *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ) } }
impl Downcast<std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___> for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ ) -> *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___  { (derived_ptr!(__p, std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___, __base) as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ ) } }
impl std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i64>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        let key = (key.as_ptr() as *mut i64);
        return LvalueRef::bind({
            temporary!(__tmp_19: (std___cpp2rust_tree_iterator_std_pair_const_long__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_19, std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_19 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_long__int___false_,
            bool,
        ),
        key: RvalueRef<i64>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        let key = (key.as_ptr() as *mut i64);
        std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: __try_emplace_12_long ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_long(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_long__int___false_,
            bool,
        ),
        key: RvalueRef<i64>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        let key = (key.as_ptr() as *mut i64);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_long__int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_long__int__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_long__int__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
        return;
    }
}
pub unsafe fn foo_16(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub unsafe fn bar_17(x: LvalueRef<u32>) {
    let x = (x.as_ptr() as *mut u32);
    (*x) = (*x).wrapping_add(1_u32);
}
pub unsafe fn inc_18(x: LvalueRef<i32>) {
    let x = (x.as_ptr() as *mut i32);
    (*x).postfix_inc();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe { Point { x: 0, y: 0 } }
    }
}
pub unsafe fn map_scalar_keys_19() {
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & i ) , ) ).as_ptr() as *mut i32 ) ) = ( ( i ) * ( i ) ) ;
            }
            i.prefix_inc();
        }
    }
    let mut key: i32 = 3;
    {
        temporary!(__tmp_20: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 9 ) ) ) && ( ( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 9 ) ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_20 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & key ) , ) ) ) ) ) , ) ) ).1 ) == ( 9 ) ) ) ))
    };
    {
        temporary!(__tmp_21: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_43 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & key ) , ) ) == ( 1_usize ) ) ) && ( ( { temporary!(__tmp_21 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & key ) , ) ); temporary!(__tmp_22 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) ); operator_eq_8 ( LvalueRef ::bind ( & mut __tmp_21 ) , LvalueRef ::bind ( & mut __tmp_22 ) , ) } ) ) ))
    };
    {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        ( * ((( { let _key: *const i32  = & ( * ((( { temporary!(__tmp_23 = 2 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_23 ) , ) } ) ).as_ptr() as *mut i32 ) ) ; std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( _key ) , ) } ) ).as_ptr() as *mut i32 ) ) = 77
    };
    ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) .postfix_inc() ;
    {
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( ( * ((( { temporary!(__tmp_24 = 4 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_24 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 77 ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_25 = 3 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_25 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 1 ) ) ) ))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::constructor_1());
    {
        temporary!(__tmp_26: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_26 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_26 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 1_u32
    };
    {
        temporary!(__tmp_27: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_27 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_27 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 2_u32
    };
    {
        temporary!(__tmp_28: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_28 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_28 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 3_u32
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_29: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_29 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_29 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 1_u32 ) ) ))
    };
    {
        temporary!(__tmp_30: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_30 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_30 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 2_u32 ) ) ))
    };
    {
        temporary!(__tmp_31: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_31 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_31 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 3_u32 ) ) ))
    };
    let mut x: i32 = 4;
    {
        temporary!(__tmp_32: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_32 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_32 ) , ) } ) ).as_ptr() as *mut u32 ) ) = ( x as u32 )
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_33: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_33 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_33 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 1_u32 ) ) ))
    };
    {
        temporary!(__tmp_34: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_34 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_34 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    {
        temporary!(__tmp_35: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_35 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_35 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 3_u32 ) ) ))
    };
    {
        temporary!(__tmp_36: i16 = ZeroInitialization::zero_init());
        foo_16 ( ( * ((( { temporary!(__tmp_36 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_36 ) , ) } ) ).as_ptr() as *mut u32 ) ) , )
    };
    {
        temporary!(__tmp_37: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_37 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_37 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 1_u32 ) ) ))
    };
    {
        temporary!(__tmp_38: i16 = ZeroInitialization::zero_init());
        bar_17 ( LvalueRef ::bind ( & mut ( * ((( { temporary!(__tmp_38 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_38 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) , )
    };
    {
        temporary!(__tmp_39: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_39 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_39 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    {
        temporary!(__tmp_40: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_41: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_42: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_40 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_40 ) , ) } ) ).as_ptr() as *mut u32 ) ) = ( ( * ((( { temporary!(__tmp_41 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_41 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) . wrapping_add ( ( * ((( { temporary!(__tmp_42 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_42 ) , ) } ) ).as_ptr() as *mut u32 ) ) )
    };
    {
        temporary!(__tmp_43: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_43 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_43 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 5_u32 ) ) ))
    };
    let mut end : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
    let mut it: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = {
        temporary!(__tmp_44: i16 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_44 = 1_i16);
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_44 ) , )
        })
    };
    object!(
        const_it,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |const_it| {
            temporary!(__tmp_46: i16 = ZeroInitialization::zero_init());
            temporary!(__tmp_45: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                const_it,
                LvalueRef::bind(temporary!(
                    __tmp_45 = ({
                        temporary!(__tmp_46 = 10_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_46 ) , )
                    })
                )),
            )
        }
    );
    let mut x1: u32 = if ({
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ =
            &it;
        operator_eq_9(LvalueRef::bind(_a), LvalueRef::bind(&end))
    }) {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::operator_arrow(
            LvalueRef::bind(&raw const it),
        ))
        .1
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = if ({
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ =
            &const_it;
        operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&end))
    }) {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::operator_arrow(
            LvalueRef::bind(&raw const const_it),
        ))
        .1
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = if {
        temporary!(__tmp_47: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & it ;
            temporary!(__tmp_47 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) );
            operator_eq_9(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_47))
        })
    } {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::operator_arrow(
            LvalueRef::bind(&raw const it),
        ))
        .1
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = if {
        temporary!(__tmp_48: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ =
                &const_it;
            temporary!(__tmp_48 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) );
            operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_48))
        })
    } {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::operator_arrow(
            LvalueRef::bind(&raw const const_it),
        ))
        .1
    };
    assert!(((x4) == (0_u32)));
    {
        temporary!(__tmp_49: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_49 = 4_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_49 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 5_u32
    };
    let mut it4: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = {
        temporary!(__tmp_50: i16 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_50 = 4_i16);
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_50 ) , )
        })
    };
    let mut p : *mut u32 = ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it4 ) , ) ) ).1 as *mut u32 ) ;
    let mut x5: u32 = (*p);
    {
        temporary!(__tmp_51: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_51 = 4_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_51 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 5_u32 ) ) ))
    };
    assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it4 ) , ) ) ).1 ) == ( 5_u32 ) ) ));
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    {
        temporary!(__tmp_52: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_52 = 4_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_52 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 6_u32 ) ) ))
    };
    assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it4 ) , ) ) ).1 ) == ( 6_u32 ) ) ));
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(
        const_it4,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |const_it4| {
            temporary!(__tmp_54: i16 = ZeroInitialization::zero_init());
            temporary!(__tmp_53: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                const_it4,
                LvalueRef::bind(temporary!(
                    __tmp_53 = ({
                        temporary!(__tmp_54 = 4_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_54 ) , )
                    })
                )),
            )
        }
    );
    assert!((( ( (( ( * ((std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ :: operator_deref ( LvalueRef::bind(&raw const const_it4 ) , ) ).as_ptr() as *const (i16, u32) ) ) ) ).1 ) == ( 6_u32 ) ) ));
    let r : *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ = & mut m ;
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 4_usize ) ) ));
    {
        temporary!(__tmp_56: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_55: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_57: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_55 = ({
                        temporary!(__tmp_56 = 4_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_56 ) , )
                    })
                );
                temporary!(__tmp_57 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_ne_12(
                    LvalueRef::bind(&mut __tmp_55),
                    LvalueRef::bind(&mut __tmp_57),
                )
            })
        )
    };
    std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(&raw mut ( * r ) . __base ) , { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& it4 )) ;
__v } , ) ;
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_59: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_58: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_60: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_58 = ({
                        temporary!(__tmp_59 = 4_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_59 ) , )
                    })
                );
                temporary!(__tmp_60 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_eq_9(
                    LvalueRef::bind(&mut __tmp_58),
                    LvalueRef::bind(&mut __tmp_60),
                )
            })
        )
    };
    {
        temporary!(__tmp_61: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_61 = 7_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_61 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 7_u32
    };
    {
        temporary!(__tmp_62: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_62 = 8_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_62 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 8_u32
    };
    {
        temporary!(__tmp_63: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_63 = 9_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_63 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 9_u32
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 6_usize ) ) ));
    {
        temporary!(__tmp_64: i16 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_64 = 10_i16);
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_43 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_64 ) , )
            }) == (0_usize))
        )
    };
    let mut key9: i32 = 9;
    {
        temporary!(__tmp_65: i16 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_65 = (key9 as i16));
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_43 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_65 ) , )
            }) == (1_usize))
        )
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 5_usize ) ) ));
    object!(
        cit,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |cit| {
            temporary!(__tmp_67: i16 = ZeroInitialization::zero_init());
            temporary!(__tmp_66: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                cit,
                LvalueRef::bind(temporary!(
                    __tmp_66 = ({
                        temporary!(__tmp_67 = 7_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_67 ) , )
                    })
                )),
            )
        }
    );
    let mut next : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(&raw mut m . __base ) , cit , ) ;
    {
        temporary!(__tmp_69: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_68: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & next ;
                temporary!(
                    __tmp_68 = ({
                        temporary!(__tmp_69 = 8_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_69 ) , )
                    })
                );
                operator_eq_9(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_68))
            })
        )
    };
    MoveAssignable::move_assign((& mut next ).bind_lvalue(), (& mut (std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(&raw mut m . __base ) , { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& next )) ;
__v } , ) )).bind_rvalue()).as_ptr() ;
    {
        temporary!(__tmp_70: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & next ;
                temporary!(__tmp_70 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_eq_9(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_70))
            })
        )
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_72: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_71: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_73: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_71 = ({
                        temporary!(__tmp_72 = 8_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_72 ) , )
                    })
                );
                temporary!(__tmp_73 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_eq_9(
                    LvalueRef::bind(&mut __tmp_71),
                    LvalueRef::bind(&mut __tmp_73),
                )
            })
        )
    };
    object!(other_map, std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___::constructor_1());
    assert!((( ( std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: size ( LvalueRef::bind(&raw const other_map . __base ) , ) ) == ( 0_usize ) ) ));
    let mut key0: (i32, i64) = ((1), (1 as i64));
    let mut value: f64 = 2_f64;
    ( * ((std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(&raw mut other_map ) , LvalueRef ::bind ( & key0 ) , ) ).as_ptr() as *mut f64 ) ) = value ;
    value = ( * ((std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(&raw mut other_map ) , LvalueRef ::bind ( & key0 ) , ) ).as_ptr() as *mut f64 ) ) ;
    assert!((( ( std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: size ( LvalueRef::bind(&raw const other_map . __base ) , ) ) == ( 1_usize ) ) ));
    assert!((( ( ( * ((std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(&raw mut other_map ) , LvalueRef ::bind ( & key0 ) , ) ).as_ptr() as *mut f64 ) ) ) == ( value ) ) ));
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 3_usize ) ) ));
    let mut k: i32 = 0;
    {
        temporary!(__tmp_74: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_74 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_74 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 5_u32 ) ) ))
    };
    k.prefix_inc();
    {
        temporary!(__tmp_75: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_75 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_75 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    k.prefix_inc();
    {
        temporary!(__tmp_76: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_76 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_76 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    object!(
        m2,
        std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___::constructor_1(
        )
    );
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: size ( LvalueRef::bind(&raw const m2 . __base ) , ) ) == ( 0_usize ) ) ));
    object!(indexes, (CxxVector<i32>), |indexes| Constructor::construct(
        (indexes),
        ()
    ));
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                CxxVector::push_back((&mut indexes).bind_lvalue(), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                CxxVector::push_back((&mut indexes).bind_lvalue(), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                CxxVector::push_back((&mut indexes).bind_lvalue(), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((indexes).size())) {
            'for_body: {
                ( * ((std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ :: operator_index_3 ( LvalueRef::bind(&raw mut m2 ) , LvalueRef ::bind ( & (*(indexes ).element((( i as usize ) ))) ) , ) ).as_ptr() as *mut bool ) ) = ( ( i ) . wrapping_rem ( 2_u32 ) != 0 ) ;
            }
            i.prefix_inc();
        }
    }
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: size ( LvalueRef::bind(&raw const m2 . __base ) , ) ) == ( (indexes ).size() ) ) ));
    let mut last: i32 = -1_i32;
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut m2 . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut m2 . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ =
                &__begin1;
            operator_ne_13(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let pair : *mut (i32, bool) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, bool) ) ) ;
                assert!((((*pair).0) > (last)));
                assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
                last = (*pair).0;
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    object!(
        m3,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    object!(
        inserted,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |inserted| {
            temporary!(__tmp_77: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_78: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_77 = 1);
                temporary!(__tmp_78 = 2);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: emplace_7_int_int_0 ( LvalueRef::bind(&raw mut m3 ) , inserted , RvalueRef ::bind ( & mut __tmp_77 ) , RvalueRef ::bind ( & mut __tmp_78 ) , )
            })
        }
    );
    assert!((((inserted).1) as bool));
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const (inserted).0),
        ))
        .1) == (2))
    );
    object!(
        not_inserted,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |not_inserted| {
            temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_80: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_79 = 1);
                temporary!(__tmp_80 = 3);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: emplace_7_int_int_0 ( LvalueRef::bind(&raw mut m3 ) , not_inserted , RvalueRef ::bind ( & mut __tmp_79 ) , RvalueRef ::bind ( & mut __tmp_80 ) , )
            })
        }
    );
    assert!((!((not_inserted).1)));
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const (not_inserted).0),
        ))
        .1) == (2))
    );
    {
        temporary!(__tmp_81: (i32, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_81 = ((4), (5)));
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: emplace_39_struct_std_pair_int__int_ ( LvalueRef::bind(&raw mut m3 . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_81 ) , )
            });
        }
    };
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: size ( LvalueRef::bind(&raw const m3 . __base ) , ) ) == ( 2_usize ) ) ));
    {
        temporary!(__tmp_82: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_82 = 1 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m3 ) , RvalueRef ::bind ( & mut __tmp_82 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 2 ) ) ))
    };
    {
        temporary!(__tmp_83: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_83 = 4 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m3 ) , RvalueRef ::bind ( & mut __tmp_83 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 5 ) ) ))
    };
    let mut hinted: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = {
        temporary!(__tmp_84: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_85: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_86: i32 = ZeroInitialization::zero_init());
        ({
            let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = {
                let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_84 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut m3 . __base ) , ) ) )) ;
                __v
            };
            temporary!(__tmp_85 = 6);
            temporary!(__tmp_86 = 7);
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: emplace_hint_40_int_int ( LvalueRef::bind(&raw mut m3 . __base ) , _hint , RvalueRef ::bind ( & mut __tmp_85 ) , RvalueRef ::bind ( & mut __tmp_86 ) , )
        })
    };
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const hinted),
        ))
        .1) == (7))
    );
    let mut key1: i32 = 1;
    object!(
        tried,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |tried| {
            temporary!(__tmp_87: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_87 = 9);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut m3 ) , tried , LvalueRef ::bind ( & key1 ) , RvalueRef ::bind ( & mut __tmp_87 ) , )
            })
        }
    );
    assert!((!((tried).1)));
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const (tried).0),
        ))
        .1) == (2))
    );
    let mut key8: i32 = 8;
    object!(
        tried_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |tried_new| {
            temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_88 = 9);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut m3 ) , tried_new , LvalueRef ::bind ( & key8 ) , RvalueRef ::bind ( & mut __tmp_88 ) , )
            })
        }
    );
    assert!((((tried_new).1) as bool));
    {
        temporary!(__tmp_89: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_89 = 8 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m3 ) , RvalueRef ::bind ( & mut __tmp_89 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 9 ) ) ))
    };
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: size ( LvalueRef::bind(&raw const m3 . __base ) , ) ) == ( 4_usize ) ) ));
    object!(points, std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::constructor_1());
    object!(
        point_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool
        )),
        |point_new| {
            temporary!(__tmp_90: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_91: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_90 = 3);
                temporary!(__tmp_91 = 4);
                std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: try_emplace_8_int_int ( LvalueRef::bind(&raw mut points ) , point_new , LvalueRef ::bind ( & key1 ) , RvalueRef ::bind ( & mut __tmp_90 ) , RvalueRef ::bind ( & mut __tmp_91 ) , )
            })
        }
    );
    assert!((((point_new).1) as bool));
    {
        temporary!(__tmp_92: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_92 = 1 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_92 ) , ) } ) ).as_ptr() as *mut Point ) ) . x ) == ( 3 ) ) ))
    };
    {
        temporary!(__tmp_93: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_93 = 1 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_93 ) , ) } ) ).as_ptr() as *mut Point ) ) . y ) == ( 4 ) ) ))
    };
    {
        temporary!(__tmp_94: Point = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_94, Point::constructor_2(&raw mut __tmp_94, 5, 6));
                std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: emplace_7_int_ref_struct_Point_0 ( LvalueRef::bind(&raw mut points ) , &raw mut __v , LvalueRef ::bind ( & mut key8 ) , RvalueRef ::bind ( & mut __tmp_94 ) , )
            });
        }
    };
    {
        temporary!(__tmp_95: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_95 = 8 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_95 ) , ) } ) ).as_ptr() as *mut Point ) ) . x ) == ( 5 ) ) ))
    };
    {
        temporary!(__tmp_96: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_96 = 8 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_96 ) , ) } ) ).as_ptr() as *mut Point ) ) . y ) == ( 6 ) ) ))
    };
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: size ( LvalueRef::bind(&raw const points . __base ) , ) ) == ( 2_usize ) ) ));
    let mut mi : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut m3 . __base ) , ) ;
    let mr: *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
        &mut (*((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
            LvalueRef::bind(&raw mut mi),
        ))
        .as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_));
    assert!(
        (((mr) == (&mut mi as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const mi),
            ))
            .0) == (4)))
    );
    let md: *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
        &mut (*((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_dec_8(
            LvalueRef::bind(&raw mut mi),
        ))
        .as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_));
    assert!(
        (((md) == (&mut mi as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const mi),
            ))
            .0) == (1)))
    );
    k = 0;
    let value_0: *const u32 = {
        temporary!(__tmp_97: i16 = ZeroInitialization::zero_init());
        ((( { temporary!(__tmp_97 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_97 ) , ) } ) ).as_ptr() as *mut u32 )
    };
    assert!((( ( ( ( ( ( ( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(&raw const m . __base ) , ) ) . wrapping_add ( ( x1 as usize ) ) ) . wrapping_add ( ( x2 as usize ) ) ) . wrapping_add ( ( x3 as usize ) ) ) . wrapping_add ( ( x4 as usize ) ) ) . wrapping_add ( ( x5 as usize ) ) ) . wrapping_add ( ( ( * value_0 ) as usize ) ) ) == ( 21_usize ) ) ));
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    object!(ptr_counts, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___::constructor_1());
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) = 1 ;
    ptr_key = (&mut pk2 as *mut i32);
    ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) = 2 ;
    ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) += 3 ;
    assert!((( ( std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: size ( LvalueRef::bind(&raw const ptr_counts . __base ) , ) ) == ( 2_usize ) ) ));
    assert!((( ( ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 5 ) ) ));
    ptr_key = (&mut pk1 as *mut i32);
    assert!((( ( ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 1 ) ) ));
    {
        temporary!(__tmp_98: *mut i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_98 = ( & mut pk2 as *mut i32 ) ); std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut ptr_counts ) , RvalueRef ::bind ( & mut __tmp_98 ) , ) } ) ).as_ptr() as *mut i32 ) ) += 1
    };
    {
        temporary!(__tmp_99: *mut i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_99 = ( & mut pk2 as *mut i32 ) ); std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut ptr_counts ) , RvalueRef ::bind ( & mut __tmp_99 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 6 ) ) ))
    };
    assert!((((pk1) == (0)) && ((pk2) == (0))));
    {
        object!(t, std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___::constructor_1());
        {
            temporary!(__tmp_100: i64 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_100 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_100 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 5
        };
        {
            temporary!(__tmp_101: i64 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_101 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_101 ) , ) } ) ).as_ptr() as *mut i32 ) ) += 3
        };
        {
            temporary!(__tmp_102: i64 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_102 = 3_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_102 ) , ) } ) ).as_ptr() as *mut i32 ) ) .postfix_inc()
        };
        let r: *mut i32 = {
            temporary!(__tmp_103: i64 = ZeroInitialization::zero_init());
            & mut ( * ((( { temporary!(__tmp_103 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_103 ) , ) } ) ).as_ptr() as *mut i32 ) )
        };
        (*r) = 6;
        let mut p: *mut i32 = {
            temporary!(__tmp_104: i64 = ZeroInitialization::zero_init());
            ( & mut ( * ((( { temporary!(__tmp_104 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_104 ) , ) } ) ).as_ptr() as *mut i32 ) ) as *mut i32 )
        };
        (*p) = 4;
        {
            temporary!(__tmp_105: i64 = ZeroInitialization::zero_init());
            inc_18 ( LvalueRef ::bind ( & mut ( * ((( { temporary!(__tmp_105 = 3_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_105 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) , )
        };
        {
            temporary!(__tmp_106: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_107: i64 = ZeroInitialization::zero_init());
            swap((((( { temporary!(__tmp_106 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_106 ) , ) } ) ).as_ptr() as *mut i32 ) ).bind_lvalue(), (((( { temporary!(__tmp_107 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_107 ) , ) } ) ).as_ptr() as *mut i32 ) ).bind_lvalue())
        };
        let mut x: i32 = {
            temporary!(__tmp_108: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_109: i64 = ZeroInitialization::zero_init());
            ( ( ( * ((( { temporary!(__tmp_108 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_108 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) + ( ( * ((( { temporary!(__tmp_109 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_109 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) )
        };
        {
            temporary!(__tmp_110: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_111: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_112: i64 = ZeroInitialization::zero_init());
            assert!((( ( ( ( ( x ) == ( 10 ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_110 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_110 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 4 ) ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_111 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_111 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 6 ) ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_112 = 3_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_112 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 2 ) ) ) ))
        };
    }
    map_scalar_keys_19();
    return 0;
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(i16, u32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i16, u32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i16, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type IndirectionResult = LvalueRef<((i32, i64), f64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<((i32, i64), f64)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut ((i32, i64), f64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    type IndirectionResult = LvalueRef<(i32, bool)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, bool)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, bool))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    type IndirectionResult = LvalueRef<(i32, Point)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Point)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Point))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    type IndirectionResult = LvalueRef<(*mut i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(*mut i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (*mut i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    type IndirectionResult = LvalueRef<(i64, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i64, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i64, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Point {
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    type IndirectionResult = LvalueRef<Const<(i16, u32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i16, u32)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i16, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Point {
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
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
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
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
