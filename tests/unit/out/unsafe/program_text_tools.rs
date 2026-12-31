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
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Json) ; type Pointer = *mut (Vec<libc::c_char>, Json) ; type Reference = LvalueRef<(Vec<libc::c_char>, Json) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Json) ; type Pointer = *const (Vec<libc::c_char>, Json) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Json) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false__ { type DifferenceType = isize ; type ValueType = (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Pointer = *mut (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Reference = LvalueRef<(libc::c_char, CxxVector<Vec<libc::c_char>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true__ { type DifferenceType = isize ; type ValueType = (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Pointer = *const (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Reference = LvalueRef<Const<(libc::c_char, CxxVector<Vec<libc::c_char>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_void_ {
    __empty: u8,
}
impl std_greater_void_ {
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) > (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: u8,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_char_ {
    __empty: u8,
}
impl std_less_char_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<libc::c_char>>,
        b: LvalueRef<Const<libc::c_char>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_char_);
        let a = (a.as_ptr() as *const libc::c_char);
        let b = (b.as_ptr() as *const libc::c_char);
        return (((*a) as i32) < ((*b) as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, Json) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, Json) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn key ( value: LvalueRef<Const<(libc::c_char, CxxVector<Vec<libc::c_char>>) >>, ) -> LvalueRef<Const<libc::c_char >> { let value = (value.as_ptr() as *const (libc::c_char, CxxVector<Vec<libc::c_char>>) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { position : <std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() , } } } }
pub static mut npos_0: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (-1_i32 as usize) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        if ((pos) > ((*this).size_)) {
            std::process::abort();
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if ((n) < (((*this).size_).wrapping_sub(pos))) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if ({
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_1(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_1(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (((*this).size_) < (other.size_)) {
            -1_i32
        } else {
            if (((*this).size_) > (other.size_)) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_45(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        'loop_: while ((pos) < ((*this).size_)) {
            'for_body: {
                if char_traits_eq_2(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = (0 as libc::c_char));
                char_traits_eq_2(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub unsafe fn operator_eq_3(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_cmp_4(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if ((order) < (0)) {
        (libcc2rs::STRONG_ORDERING_LESS)
    } else {
        if ((order) > (0)) {
            (libcc2rs::STRONG_ORDERING_GREATER)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUIVALENT)
        }
    };
}
pub unsafe fn operator_shl_5(
    out: LvalueRef<Stream>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    return LvalueRef::bind({
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_1 = std::slice::from_raw_parts(
                        (std_basic_string_view_char__std_char_traits_char__::data(
                            LvalueRef::bind(&raw const chars),
                        )),
                        (std_basic_string_view_char__std_char_traits_char__::size(
                            LvalueRef::bind(&raw const chars),
                        ))
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                ))),
            ));
            &mut (*out)
        })
    });
}
pub unsafe fn operator_literal_sv_6(
    mut chars: *const libc::c_char,
    mut n: usize,
) -> std_basic_string_view_char__std_char_traits_char__ {
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, chars, n);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__
{
    stream_: *mut Stream,
    delimiter_: *const libc::c_char,
}
impl std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { pub unsafe fn constructor_2(this: *mut Self, stream: LvalueRef<Stream >, mut delimiter: *const libc::c_char , ) { let stream = (stream.as_ptr() as *mut Stream ); (&raw mut (*this).stream_).write(( stream ) ); (&raw mut (*this).delimiter_).write(delimiter ); } pub unsafe fn operator_assign_3 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > { let this = (this.as_ptr() as *mut std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); {(( * ( * this ) . stream_ ) ).put_str(&string_bytes((&( * value ) )));} ;
if ! ( ( ( * this ) . delimiter_ ).is_null() ) { {(( * ( * this ) . stream_ ) ).put_str(::std::ffi::CStr::from_ptr((( * this ) . delimiter_ ) as *const libc::c_char).to_bytes());} ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > { let this = (this.as_ptr() as *mut std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ); return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > { let this = (this.as_ptr() as *mut std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ); return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { type DifferenceType = isize ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) {
        let args = (args.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        {
            temporary!(__tmp_2: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_2 = CxxAllocator::zero_init());
                basic_string_construct_7(
                    &raw mut (*this).value,
                    LvalueRef::bind(args),
                    LvalueRef::bind(&mut __tmp_2),
                )
            })
        };
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_list_link,
    pub value: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_list_link>
    for std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_list_link { unsafe fn downcast(__p: *mut std___cpp2rust_list_link ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = BidirectionalIteratorTag ; }
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); let mut old : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_8(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
}
impl std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).end_).write((Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link ) ); (&raw mut (*this).size_).write(0_usize ); std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_6(this: *mut Self, other: LvalueRef<Const<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).end_).write((Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link ) ); (&raw mut (*this).size_).write(0_usize ); std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: __reset ( LvalueRef::bind(this ) , ) ;
{ temporary!(__tmp_3: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( { let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: end_19 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _first: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: begin_17 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: end_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: insert_49_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _position , _first , _last , ) } ) } ;
} pub unsafe fn constructor_7(this: *mut Self, other: RvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).end_).write(( * other ) . end_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); ( * other ) . end_ = (Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link ) ;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . end_ ) . next ) ;
__v } ;
} pub unsafe fn begin_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * ( * this ) . end_ ) . next ) ;
__v } ;
} pub unsafe fn end_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . end_ ) ;
__v } ;
} pub unsafe fn end_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * this ) . end_ ) ;
__v } ;
} pub unsafe fn back_35 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . previous , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn erase_51 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut next : *mut std___cpp2rust_list_link = ( * position . __link_ ) . next ;
;
;
{ let __p = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: __unlink ( LvalueRef::bind(this ) , position . __link_ , ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_52 ( this: LvalueRef<Self> , mut first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { { temporary!(__tmp_5: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());temporary!(__tmp_4: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_4, std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __tmp_4, LvalueRef::bind(temporary!(__tmp_5 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: erase_51 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut link : *mut std___cpp2rust_list_link = ( * ( * this ) . end_ ) . next ;
;
;
'loop_: while ( ( link ) != ( ( * this ) . end_ ) ) { let mut next : *mut std___cpp2rust_list_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . end_ ).bind_lvalue(), (& mut ( * other ) . end_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * ( * this ) . end_ ) . next = ( * this ) . end_ ;
( * ( * this ) . end_ ) . previous = ( * this ) . end_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __link ( this: LvalueRef<Self> , mut next : *mut std___cpp2rust_list_link , mut link : *mut std___cpp2rust_list_link , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * link ) . next = next ;
( * link ) . previous = ( * next ) . previous ;
( * ( * next ) . previous ) . next = link ;
( * next ) . previous = link ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, link ) ;
__v } ;
} unsafe fn __unlink ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_list_link , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * ( * link ) . previous ) . next = ( * link ) . next ;
( * ( * link ) . next ) . previous = ( * link ) . previous ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
} pub unsafe fn assign_12_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: begin_16 ( LvalueRef::bind(this ) , ) ;
;
;
'loop_: while { temporary!(__tmp_6: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( ! ( ( { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_6 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: end_19 ( LvalueRef::bind(this ) , ) ); operator_eq_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_6 ) , ) } ) ) ) && ( ! ( ( { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) ) } { match ((((std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_7, __tmp_8,) => { {( * __tmp_7 ) = ((( * __tmp_8 ) ).clone()) ;
} } } ;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} if ( { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_9: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( { let _last: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_9 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: end_19 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: erase_52 ( LvalueRef::bind(this ) , { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& position )) ;
__v } , _last , ) } ) } ;
} else { { temporary!(__tmp_10: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( { let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_10 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: end_19 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: insert_49_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _position , first , last , ) } ) } ;
} } pub unsafe fn emplace_back_43_class_std_basic_string_view_char__ref ( this: LvalueRef<Self> , args: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__ ); ( { let _next: *mut std___cpp2rust_list_link  = ( * this ) . end_ ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: __link ( LvalueRef::bind(this ) , _next , (base_ptr!({ let __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_list_link ) , ) } ) ;
return LvalueRef ::bind ( ((std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: back_35 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
} pub unsafe fn insert_49_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut before : *mut std___cpp2rust_list_link = ( * position . __link_ ) . previous ;
;
;
'loop_: while ! ( ( { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: __link ( LvalueRef::bind(this ) , position . __link_ , (base_ptr!({ let __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p, LvalueRef::bind(& ( * ((std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) )) ;
__p } , __base) as *mut std___cpp2rust_list_link ) , ) ;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * before ) . next ) ;
__v } ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . end_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { ( { let _first: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: begin_17 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: end_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: assign_12_class_std___cpp2rust_list_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( this ) != ( ( other ) ) ) { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: clear ( LvalueRef::bind(this ) , ) ;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, Json) >>, ) { let args = (args.as_ptr() as *const (Vec<libc::c_char>, Json) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, Json),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ { pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(libc::c_char, CxxVector<Vec<libc::c_char>>) >>, ) { let args = (args.as_ptr() as *const (libc::c_char, CxxVector<Vec<libc::c_char>>) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<libc::c_char >, ) { let key = (key.as_ptr() as *mut libc::c_char ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
Constructor::construct((&raw mut (*&raw mut (*this).value).1), ()) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (libc::c_char, CxxVector<Vec<libc::c_char>>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) } }
impl std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, Json) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Json) ; type Pointer = *mut (Vec<libc::c_char>, Json) ; type Reference = LvalueRef<(Vec<libc::c_char>, Json) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Json) ; type Pointer = *const (Vec<libc::c_char>, Json) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Json) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(libc::c_char, CxxVector<Vec<libc::c_char>>) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (libc::c_char, CxxVector<Vec<libc::c_char>>) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) ) . value as *mut (libc::c_char, CxxVector<Vec<libc::c_char>>) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type DifferenceType = isize ; type ValueType = (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Pointer = *mut (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Reference = LvalueRef<(libc::c_char, CxxVector<Vec<libc::c_char>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______true_ { type DifferenceType = isize ; type ValueType = (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Pointer = *const (libc::c_char, CxxVector<Vec<libc::c_char>>) ; type Reference = LvalueRef<Const<(libc::c_char, CxxVector<Vec<libc::c_char>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_void_,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ { pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, Json)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, Json)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_void_ >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, Json)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, Json)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: insert_37_const_struct_std_pair_const_class_std_basic_string_char___class_Json__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
{ let __p = node ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); { return { temporary!(__tmp_11: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_11, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_11 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_37_const_struct_std_pair_const_class_std_basic_string_char___class_Json__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, Json) , mut last : *const (Vec<libc::c_char>, Json) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_12 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: end_16 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__::constructor_1_1(__p, LvalueRef::bind(& ( * first ) )) ;
__p } , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __lower_bound_71_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_char_,
}
impl std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_char_ >::default() ); std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<libc::c_char >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); let key = (key.as_ptr() as *const libc::c_char ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(&raw mut __v, std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __lower_bound_71_char ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<libc::c_char >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base) as *const std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) ) . value ) , ) ).as_ptr() as *const libc::c_char ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<libc::c_char >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); let key = (key.as_ptr() as *const libc::c_char ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const libc::c_char ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const libc::c_char ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , ) -> std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const libc::c_char ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const libc::c_char ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_1_1(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______, __base) as *const std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __lower_bound_71_char ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<libc::c_char >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); let key = (key.as_ptr() as *const libc::c_char ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const libc::c_char ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ >, ) -> LvalueRef<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_map_std_basic_string_char___Json__std_less_void___value_compare {
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___Json__std_less_void___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ ) -> *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_ ) -> *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___  { (derived_ptr!(__p, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___, __base) as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ ) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_9(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, Json)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, Json)> ); { temporary!(__tmp_13: CxxInitializerList<(Vec<libc::c_char>, Json)> = ZeroInitialization::zero_init());std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___std_less_void___true_::constructor_5(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_13 = ( * __a0 ) .clone() )) ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_char__std_vector_std_basic_string_char____value_compare {
    compare_: std_less_char_,
}
impl std_map_char__std_vector_std_basic_string_char____value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub __base : std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ , }
impl Upcast<std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_> for std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { unsafe fn upcast(__p: *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ) -> *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ) } }
impl Downcast<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______> for std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ ) -> *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______  { (derived_ptr!(__p, std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base) as *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ) } }
impl std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<libc::c_char >, ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this = (this.as_ptr() as *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); let key = (key.as_ptr() as *mut libc::c_char ); return LvalueRef ::bind ( { temporary!(__tmp_14: (std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_14, std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_14 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_, bool) , key: RvalueRef<libc::c_char >, ) { let this = (this.as_ptr() as *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); let key = (key.as_ptr() as *mut libc::c_char ); std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: __try_emplace_12_char ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_char ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_, bool) , key: RvalueRef<libc::c_char >, ) { let this = (this.as_ptr() as *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ); let key = (key.as_ptr() as *mut libc::c_char ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Doc_Impl_ {
    __empty: u8,
}
impl std_default_delete_Doc_Impl_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Doc_Impl) {
        let this = (this.as_ptr() as *const std_default_delete_Doc_Impl_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Doc_Impl>()) > (0_usize)),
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
impl std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Doc_Impl,
        _a1: LvalueRef<std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_ {
    pub pointer_: *mut Doc_Impl,
}
impl std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Doc_Impl) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Doc_Impl) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_);
        let mut deleter: std_default_delete_Doc_Impl_ = <std_default_delete_Doc_Impl_>::default();
        std_default_delete_Doc_Impl_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Doc_Impl) {
        std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    data_: std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_,
}
impl std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__);
        std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Doc_Impl {
        let this = (this.as_ptr() as *const std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Doc_Impl {
        let this = (this.as_ptr() as *mut std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__);
        let mut p: *mut Doc_Impl = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Doc_Impl = (*this).data_.pointer_;
                std___unique_ptr_data_Doc_Impl_ptr__std_default_delete_Doc_Impl___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_17(
    __return: *mut std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__,
) {
    std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::constructor_3_1(__return, {
        let __p: *mut Doc_Impl = Box::leak(Box::new(<Doc_Impl>::zero_init()));
        Doc_Impl::constructor_1(__p);
        __p
    });
    return;
}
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
impl std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<(std_basic_string_view_char__std_char_traits_char__, std_basic_string_view_char__std_char_traits_char__) >, ) { let value = (value.as_ptr() as *mut (std_basic_string_view_char__std_char_traits_char__, std_basic_string_view_char__std_char_traits_char__) ); (&raw mut (*this).value_).write({ let __p: *mut (std_basic_string_view_char__std_char_traits_char__, std_basic_string_view_char__std_char_traits_char__)  = Box::leak(Box::new(<(std_basic_string_view_char__std_char_traits_char__, std_basic_string_view_char__std_char_traits_char__) >::zero_init())); Constructor::construct((__p), ((value ).bind_rvalue(),)) ;
__p } ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____
{
    value_: *mut (
        std_basic_string_view_char__std_char_traits_char__,
        std_basic_string_view_char__std_char_traits_char__,
    ),
}
impl std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn operator_arrow_24 ( this: LvalueRef<Self> , ) -> *mut (std_basic_string_view_char__std_char_traits_char__, std_basic_string_view_char__std_char_traits_char__) { let this = (this.as_ptr() as *mut std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ ); return ( * this ) . value_ ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ ); return ! ( ( ( * this ) . value_ ).is_null() ) ;
} pub unsafe fn has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ ); return ! ( ( ( * this ) . value_ ).is_null() ) ;
} }
impl Destructible for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ ); { let __p = ( * this ) . value_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { fn default() -> Self { unsafe { std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { value_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable {
    __empty: u8,
}
impl std_cpp2rust_optional_unusable {}
impl std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { }
pub type Json_K = u32;
pub const Json_K_N: Json_K = 0;
pub const Json_K_B: Json_K = 1;
pub const Json_K_D: Json_K = 2;
pub const Json_K_S: Json_K = 3;
pub const Json_K_A: Json_K = 4;
pub const Json_K_O: Json_K = 5;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_18 { pub b_ : bool , pub d_ : f64 , pub s_ : *mut Vec<libc::c_char> , pub a_ : *mut CxxVector<Json> , pub o_ : *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ , }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Json {
    k_: Json_K,
    anon_18: anon_18,
}
impl Json {
    unsafe fn kill(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Json);
        if (((*this).k_ as i32) == (Json_K_S as i32)) {
            {
                let __p = (*this).anon_18.s_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        } else if (((*this).k_ as i32) == (Json_K_A as i32)) {
            {
                let __p = (*this).anon_18.a_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        } else if (((*this).k_ as i32) == (Json_K_O as i32)) {
            {
                let __p = (*this).anon_18.o_;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        (*this).k_ = Json_K_N;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).k_).write(Json_K_N);
        (&raw mut (*this).anon_18).write(anon_18 { d_: 0_f64 });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        Json::constructor_1(this);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut b: bool) {
        (&raw mut (*this).k_).write(Json_K_B);
        (&raw mut (*this).anon_18).write(anon_18 { b_: b });
    }
    pub unsafe fn constructor_4(this: *mut Self, mut d: f64) {
        (&raw mut (*this).k_).write(Json_K_D);
        (&raw mut (*this).anon_18).write(anon_18 { d_: d });
    }
    pub unsafe fn constructor_5(this: *mut Self, mut i: i32) {
        Json::constructor_4(this, (i as f64));
    }
    pub unsafe fn constructor_6(this: *mut Self, mut s: *const libc::c_char) {
        {
            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Json::constructor_7(
                this,
                ParameterObject::bind(temporary!(
                    __tmp_15 = std::slice::from_raw_parts(
                        (s),
                        (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn constructor_7(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).k_).write(Json_K_S);
        (&raw mut (*this).anon_18).write(anon_18 {
            s_: (Box::leak(Box::new(std::mem::replace((&mut (*s)), vec![0])))
                as *mut Vec<libc::c_char>),
        });
    }
    pub unsafe fn constructor_8(this: *mut Self, a: ParameterObject<CxxVector<Json>>) {
        let a = (a.as_ptr() as *mut CxxVector<Json>);
        (&raw mut (*this).k_).write(Json_K_A);
        (&raw mut (*this).anon_18).write(anon_18 {
            a_: {
                let __p: *mut CxxVector<Json> = Box::leak(Box::new(<CxxVector<Json>>::zero_init()));
                Constructor::construct((__p), ((a).bind_rvalue(),));
                __p
            },
        });
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        o: ParameterObject<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >,
    ) {
        let o = (o.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ );
        (&raw mut (*this).k_).write(Json_K_O);
        (&raw mut (*this).anon_18).write(anon_18 { o_ : { let __p: *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___  = Box::leak(Box::new(<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >::zero_init())); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_4(__p, RvalueRef::bind(o )) ;
__p } } );
    }
    pub unsafe fn constructor_10(this: *mut Self, j: LvalueRef<Const<Json>>) {
        let j = (j.as_ptr() as *const Json);
        (&raw mut (*this).k_).write((*j).k_);
        (&raw mut (*this).anon_18).write(anon_18 { d_: 0_f64 });
        switch!(match ((*this).k_ as i32) {
            __v if __v == (Json_K_S as i32) => {
                (*this).anon_18.s_ =
                    (Box::leak(Box::new((*(*j).anon_18.s_).clone())) as *mut Vec<libc::c_char>);
                break;
            }
            __v if __v == (Json_K_A as i32) => {
                (*this).anon_18.a_ = {
                    let __p: *mut CxxVector<Json> =
                        Box::leak(Box::new(<CxxVector<Json>>::zero_init()));
                    Constructor::construct((__p), (((*j).anon_18.a_).bind_lvalue_const(),));
                    __p
                };
                break;
            }
            __v if __v == (Json_K_O as i32) => {
                (*this).anon_18.o_ = {
                    let __p: *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___  = Box::leak(Box::new(<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ >::zero_init()));
                    std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_3(__p, LvalueRef::bind(& ( * ( * j ) . anon_18 . o_ ) )) ;
                    __p
                };
                break;
            }
            __v if __v == (Json_K_B as i32) => {
                (*this).anon_18.b_ = (*j).anon_18.b_;
                break;
            }
            _ => {
                (*this).anon_18.d_ = (*j).anon_18.d_;
            }
        });
    }
    pub unsafe fn constructor_11(this: *mut Self, j: RvalueRef<Json>) {
        let j = (j.as_ptr() as *mut Json);
        (&raw mut (*this).k_).write(Json_K_N);
        (&raw mut (*this).anon_18).write(anon_18 { d_: 0_f64 });
        Json::swap(LvalueRef::bind(this), LvalueRef::bind(j));
    }
    pub unsafe fn copy_assign(this: LvalueRef<Self>, j: ParameterObject<Json>) -> LvalueRef<Json> {
        let j = (j.as_ptr() as *mut Json);
        let this = (this.as_ptr() as *mut Json);
        Json::swap(LvalueRef::bind(this), LvalueRef::bind(j));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, j: LvalueRef<Json>) {
        let this = (this.as_ptr() as *mut Json);
        let j = (j.as_ptr() as *mut Json);
        let mut t: [libc::c_char; 8] = [(0 as libc::c_char); 8];
        swap(
            (&mut (*this).k_).bind_lvalue(),
            (&mut (*j).k_).bind_lvalue(),
        );
        ({
            let _n: u64 = (::std::mem::size_of::<[libc::c_char; 8]>() as u64);
            let _out: *mut libc::c_char = t.as_mut_ptr();
            copy_n_19(
                ((&mut (*this).anon_18.d_ as *mut f64) as *mut libc::c_char),
                _n,
                _out,
            )
        });
        (*this).anon_18.d_ = (*j).anon_18.d_;
        ({
            let _first: *mut libc::c_char = t.as_mut_ptr();
            let _n: u64 = (::std::mem::size_of::<[libc::c_char; 8]>() as u64);
            copy_n_19(
                _first,
                _n,
                ((&mut (*j).anon_18.d_ as *mut f64) as *mut libc::c_char),
            )
        });
    }
}
impl Destructible for Json {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Json);
        Json::kill(LvalueRef::bind(this));
    }
}
impl CopyAssignable for Json {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Json::constructor_10(LvalueRef::bind((src.as_ptr() as *const Json)))
        );
        Json::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for Json {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Json::constructor_11(RvalueRef::bind((src.as_ptr() as *mut Json)))
        );
        Json::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct Doc {
    p_: std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__,
}
impl Doc {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_unique_17(&raw mut (*this).p_);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<Doc>) {
        let _a0 = (_a0.as_ptr() as *mut Doc);
        std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::constructor_6(
            &raw mut (*this).p_,
            RvalueRef::bind(&mut (*_a0).p_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
struct Doc_Impl { pub lines : std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl Doc_Impl {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Doc_Impl>>) {
        let _a0 = (_a0.as_ptr() as *const Doc_Impl);
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*this).lines, LvalueRef::bind(& ( * _a0 ) . lines )) ;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Doc_Impl>) {
        let _a0 = (_a0.as_ptr() as *mut Doc_Impl);
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(&raw mut (*this).lines, RvalueRef::bind(& mut ( * _a0 ) . lines )) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(&raw mut (*this).lines) ;
    }
}
impl Doc {}
impl Destructible for Doc {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Doc);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).p_));
    }
}
impl Doc {}
impl Doc {
    pub unsafe fn add(
        this: LvalueRef<Self>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<Doc> {
        let this = (this.as_ptr() as *mut Doc);
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: emplace_back_43_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw mut ( * std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . p_ ) , ) ) . lines ) , LvalueRef ::bind ( & mut s ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Doc {
    pub unsafe fn str(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const Doc);
        {
            temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                let _first: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: begin_16 ( LvalueRef::bind(&raw mut ( * std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . p_ ) , ) ) . lines ) , ) ;
                let _last: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: end_19 ( LvalueRef::bind(&raw mut ( * std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . p_ ) , ) ) . lines ) , ) ;
                temporary!(
                    __tmp_16,
                    literal_s_20(&raw mut __tmp_16, c"".as_ptr(), 0_usize,)
                );
                accumulate_21(
                    __return,
                    _first,
                    _last,
                    ParameterObject::bind(&mut __tmp_16),
                    FnPtr::<
                        fn(
                            *mut Vec<libc::c_char>,
                            ParameterObject<Vec<libc::c_char>>,
                            LvalueRef<Const<Vec<libc::c_char>>>,
                        ),
                    >::new(
                        |__return: *mut Vec<libc::c_char>,
                         a: ParameterObject<Vec<libc::c_char>>,
                         b: LvalueRef<Const<Vec<libc::c_char>>>| {
                            unsafe {
                                let a = (a.as_ptr() as *mut Vec<libc::c_char>);
                                let b = (b.as_ptr() as *const Vec<libc::c_char>);
                                __return.write(if (*a).len() <= 1 {
                                    (*b).clone()
                                } else {
                                    {
                                        let mut __s = ({
                                            let mut __s = (std::mem::replace((&mut (*a)), vec![0]));
                                            __s.append_chars(&[('|' as libc::c_char)]);
                                            __s
                                        });
                                        __s.append_chars((*b).chars());
                                        __s
                                    }
                                });
                                return;
                            }
                        },
                    ),
                )
            })
        };
        return;
    }
}
pub static mut alive_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted_W1_ {
    __empty: u8,
}
impl Counted_W1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_22)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Counted_W1_>>) {
        let _a0 = (_a0.as_ptr() as *const Counted_W1_);
        (&raw mut (*this).__empty).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_22)).prefix_inc();
    }
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<W1>> {
        let this = (this.as_ptr() as *const Counted_W1_);
        return LvalueRef::bind(&(*(derived_ptr!(this, W1, __base) as *const W1)));
    }
    pub unsafe fn tag(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const Counted_W1_);
        __return.write({
            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __tmp2 = ({
                    let mut __s = ::std::slice::from_raw_parts(
                        (c"<".as_ptr()),
                        libc::strlen((c"<".as_ptr())),
                    )
                    .to_vec();
                    __s.extend_from_slice(
                        (&(*temporary!(
                            __tmp_17,
                            W1::name(
                                LvalueRef::bind(
                                    &raw const (*((Counted_W1_::self_(LvalueRef::bind(this),))
                                        .as_ptr()
                                        as *const W1))
                                ),
                                &raw mut __tmp_17,
                            )
                        ))),
                    );
                    __s
                });
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    (c">".as_ptr()),
                    (0..).position(|i| *(c">".as_ptr()).add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            }
        });
        return;
    }
}
impl Destructible for Counted_W1_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Counted_W1_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_22)).prefix_dec();
    }
}
pub static mut alive_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted_W2_ {
    __empty: u8,
}
impl Counted_W2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_23)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Counted_W2_>>) {
        let _a0 = (_a0.as_ptr() as *const Counted_W2_);
        (&raw mut (*this).__empty).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_23)).prefix_inc();
    }
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<W2>> {
        let this = (this.as_ptr() as *const Counted_W2_);
        return LvalueRef::bind(&(*(derived_ptr!(this, W2, __base) as *const W2)));
    }
    pub unsafe fn tag(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const Counted_W2_);
        __return.write({
            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __tmp2 = ({
                    let mut __s = ::std::slice::from_raw_parts(
                        (c"<".as_ptr()),
                        libc::strlen((c"<".as_ptr())),
                    )
                    .to_vec();
                    __s.extend_from_slice(
                        (&(*temporary!(
                            __tmp_18,
                            W2::name(
                                LvalueRef::bind(
                                    &raw const (*((Counted_W2_::self_(LvalueRef::bind(this),))
                                        .as_ptr()
                                        as *const W2))
                                ),
                                &raw mut __tmp_18,
                            )
                        ))),
                    );
                    __s
                });
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    (c">".as_ptr()),
                    (0..).position(|i| *(c">".as_ptr()).add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            }
        });
        return;
    }
}
impl Destructible for Counted_W2_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Counted_W2_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut alive_23)).prefix_dec();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct W1 {
    pub __base: Counted_W1_,
}
impl Upcast<Counted_W1_> for W1 {
    unsafe fn upcast(__p: *mut W1) -> *mut Counted_W1_ {
        (base_ptr!(__p, __base) as *mut Counted_W1_)
    }
}
impl Downcast<W1> for Counted_W1_ {
    unsafe fn downcast(__p: *mut Counted_W1_) -> *mut W1 {
        (derived_ptr!(__p, W1, __base) as *mut W1)
    }
}
impl W1 {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const W1);
        __return.write(
            std::slice::from_raw_parts(
                (c"w1".as_ptr()),
                (0..).take_while(|&i| *(c"w1".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W1>>) {
        let _a0 = (_a0.as_ptr() as *const W1);
        Counted_W1_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W1>) {
        let _a0 = (_a0.as_ptr() as *mut W1);
        Counted_W1_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Counted_W1_::constructor_1(&raw mut (*this).__base);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct W2 {
    pub __base: Counted_W2_,
}
impl Upcast<Counted_W2_> for W2 {
    unsafe fn upcast(__p: *mut W2) -> *mut Counted_W2_ {
        (base_ptr!(__p, __base) as *mut Counted_W2_)
    }
}
impl Downcast<W2> for Counted_W2_ {
    unsafe fn downcast(__p: *mut Counted_W2_) -> *mut W2 {
        (derived_ptr!(__p, W2, __base) as *mut W2)
    }
}
impl W2 {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const W2);
        __return.write(
            std::slice::from_raw_parts(
                (c"w2".as_ptr()),
                (0..).take_while(|&i| *(c"w2".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W2>>) {
        let _a0 = (_a0.as_ptr() as *const W2);
        Counted_W2_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W2>) {
        let _a0 = (_a0.as_ptr() as *mut W2);
        Counted_W2_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Counted_W2_::constructor_1(&raw mut (*this).__base);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Money {
    pub c: i64,
}
pub unsafe fn operator_shr_24(is: LvalueRef<Stream>, m: LvalueRef<Money>) -> LvalueRef<Stream> {
    let is = (is.as_ptr() as *mut Stream);
    let m = (m.as_ptr() as *mut Money);
    let mut d: libc::c_char = (0 as libc::c_char);
    let mut w: i64 = 0_i64;
    let mut f: i64 = 0_i64;
    if (!(*match (({
        (*is).extract((&mut d));
        &raw mut (*is)
    } as *mut Stream),)
    {
        (__tmp_19,) => {
            (*__tmp_19).extract((&mut w));
            &mut (*__tmp_19)
        }
    })
    .is_failed())
        && ((d as i32) == (('$' as libc::c_char) as i32))
        && (((*is).get()) == (('.' as libc::c_char) as i32))
        && (!(*{
            (*is).extract((&mut f));
            &mut (*is)
        })
        .is_failed())
    {
        (*m).c = (((w) * (100_i64)) + (f));
    } else {
        (*is).set_state((Stream::FAIL));
    }
    return LvalueRef::bind(is);
}
pub unsafe fn group_25(
    __return: *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______,
    b: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    e: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut f: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> libc::c_char>,
) {
    let b = (b.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let e = (e.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    object!(m, std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_1());
    'loop_: while NotEqualComparable::is_not_equal((b).bind_lvalue_const(), (e).bind_lvalue_const())
    {
        'for_body: {
            {
                temporary!(__tmp_20: libc::c_char = ZeroInitialization::zero_init());
                CxxVector::push_back((((( { temporary!(__tmp_20 = f .call ( LvalueRef ::bind ( & ( * ((Indirection::indirection((b ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ); std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_20 ) , ) } ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ).bind_lvalue(), (((Indirection::indirection((b ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ).bind_lvalue_const())
            };
        }
        PrefixIncrement::prefix_increment((b).bind_lvalue()).as_ptr();
    }
    std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_4(__return, RvalueRef::bind(& mut m )) ;
    return;
}
pub unsafe fn kv_26(
    __return: *mut std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____,
    mut s: std_basic_string_view_char__std_char_traits_char__,
) {
    let mut p: usize = std_basic_string_view_char__std_char_traits_char__::find_45(
        LvalueRef::bind(&raw const s),
        ('=' as libc::c_char),
        0_usize,
    );
    if ((p) == (18446744073709551615 as usize)) {
        __return .write ( <std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ >::default() ) ;
        return;
    }
    {
        temporary!(__tmp_21: (std_basic_string_view_char__std_char_traits_char__, std_basic_string_view_char__std_char_traits_char__) = ZeroInitialization::zero_init());
        std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::constructor_6_1(__return, RvalueRef::bind(temporary!(__tmp_21 = ((std_basic_string_view_char__std_char_traits_char__ :: substr ( LvalueRef::bind(&raw const s ) , 0_usize , p , ) ), (std_basic_string_view_char__std_char_traits_char__ :: substr ( LvalueRef::bind(&raw const s ) , ( p ) . wrapping_add ( 1_usize ) , (18446744073709551615 as usize ) , ) )) ) ))
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(d, Doc::constructor_1());
    object!(
        e,
        Doc::constructor_2(RvalueRef::bind(
            ((Doc::add(
                LvalueRef::bind(
                    &raw mut (*((Doc::add(LvalueRef::bind(&raw mut d), {
                        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                            ZeroInitialization::zero_init();
                        std_basic_string_view_char__std_char_traits_char__::constructor_4(
                            &raw mut __v,
                            c"a".as_ptr(),
                        );
                        __v
                    },))
                    .as_ptr() as *mut Doc))
                ),
                operator_literal_sv_6(c"bb".as_ptr(), 2_usize,),
            ))
            .as_ptr() as *mut Doc)
        ))
    );
    {
        temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_22,
                        Doc::str(LvalueRef::bind(&raw const e), &raw mut __tmp_22,)
                    ))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        object!(a, W1::constructor_1());
        object!(b, W1::constructor_2(LvalueRef::bind(&a)));
        object!(c, W2::constructor_1());
        {
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                {
                    {
                        match (({
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                (&(*temporary!(
                                    __tmp_24,
                                    Counted_W1_::tag(
                                        LvalueRef::bind(&raw const a.__base),
                                        &raw mut __tmp_24,
                                    )
                                ))),
                            ));
                            &raw mut (*libcc2rs::cout_unsafe())
                        } as *mut Stream),)
                        {
                            (__tmp_23,) => {
                                (*__tmp_23).put_str(&string_bytes(
                                    (&(*temporary!(
                                        __tmp_25,
                                        Counted_W2_::tag(
                                            LvalueRef::bind(&raw const c.__base),
                                            &raw mut __tmp_25,
                                        )
                                    ))),
                                ));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe())
                                .put((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_22)));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe())
                            .put((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_23)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
    }
    {
        {
            (*libcc2rs::cout_unsafe())
                .put((*std::cell::LazyCell::force_mut(&mut *&raw mut alive_22)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut is: Stream = {
        temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                (&mut (*(temporary!(
                    __tmp_26 = std::slice::from_raw_parts(
                        (c"$3.25 $4.10 x".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"$3.25 $4.10 x".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_is = DestroyGuard::new(&raw mut is);
    let mut m: Money = <Money>::default();
    let mut t: i64 = 0_i64;
    'loop_: while !(*(({
        let _is: *mut Stream = &mut is;
        operator_shr_24(LvalueRef::bind(_is), LvalueRef::bind(&mut m))
    })
    .as_ptr() as *mut Stream))
        .is_failed()
    {
        t += m.c;
    }
    {
        match ((match (({
            (*libcc2rs::cout_unsafe()).put((t));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_28,) => {
                (*__tmp_28).put(((is).is_eof()));
                &raw mut (*__tmp_28)
            }
        } as *mut Stream),)
        {
            (__tmp_27,) => {
                (*__tmp_27).put(((is).is_failed()));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(ws, (CxxVector<Vec<libc::c_char>>), |ws| {
        temporary!(__tmp_29: [ Vec<libc::c_char> ; 5] = ZeroInitialization::zero_init());
        Constructor::construct(
            (ws),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_29 = [
                        std::slice::from_raw_parts(
                            (c"apple".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"apple".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"bob".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"bob".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"cat".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"cat".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"alice".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"alice".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"bed".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"bed".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>),
                5,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_30: std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ = ZeroInitialization::zero_init());
        let __range1 : *mut std_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______std_less_char___std_allocator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ = { temporary!(__tmp_31: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_32: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_30, ( { temporary!(__tmp_31 = (ws ).begin() ); temporary!(__tmp_32 = (ws ).end() ); group_25 ( &raw mut __tmp_30 , ParameterObject::bind(& mut __tmp_31) , ParameterObject::bind(& mut __tmp_32) , FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> libc::c_char >::new ( | s: LvalueRef<Const<Vec<libc::c_char> >>, | -> libc::c_char { unsafe { let s = (s.as_ptr() as *const Vec<libc::c_char> ); return ( & ( * s ) ) [ ( 0_usize ) ] ;
} } ) , ) } ) ) } ;
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ = std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: begin_13 ( LvalueRef::bind(&raw mut ( * __range1 ) . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ = std___cpp2rust_tree_char__std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std___cpp2rust_key_of_map_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_less_char___true_ :: end_16 ( LvalueRef::bind(&raw mut ( * __range1 ) . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_  = & __begin1 ;
            operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_27 : *mut (libc::c_char, CxxVector<Vec<libc::c_char>>) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (libc::c_char, CxxVector<Vec<libc::c_char>>) ) ) ;
                let k: *const libc::c_char = &mut *(*__decomp_27).get_mut::<0>();
                let v: *mut CxxVector<Vec<libc::c_char>> = &mut *(*__decomp_27).get_mut::<1>();
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((*k));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((':' as libc::c_char));
                    }
                };
                {
                    temporary!(__tmp_33: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                    temporary!(__tmp_34: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                    ({
                        temporary!(__tmp_33 = (*v).begin());
                        temporary!(__tmp_34 = (*v).end());
                        copy_28(
                            ParameterObject::bind(&mut __tmp_33),
                            ParameterObject::bind(&mut __tmp_34),
                            {
                                let mut __v: std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__  = ZeroInitialization::zero_init();
                                std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::constructor_2(&raw mut __v, LvalueRef::bind(& mut (*libcc2rs::cout_unsafe()) ), c"," .as_ptr() ) ;
                                __v
                            },
                        )
                    })
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    {
        object!(r, (std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ ), |r| kv_26 ( r , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, c"key=val" .as_ptr() ) ;
__v } , ) );
        if std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ :: to_bool ( LvalueRef::bind(&raw const r ) , ) { { temporary!(__tmp_38: std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ = ZeroInitialization::zero_init());match ((match ((((( { let _out: *mut Stream  = & mut (*match ((((( { let _out: *mut Stream  = & mut (*libcc2rs::cout_unsafe()) ; operator_shl_5 ( LvalueRef ::bind ( _out ) , (( * std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ :: operator_arrow_24 ( LvalueRef::bind(&raw mut r ) , ) ) ).0 , ) } ) ).as_ptr() as *mut Stream )  as *mut Stream ),) { (__tmp_37,) => { {(( * __tmp_37 ) ).put((( '/' as libc::c_char ) ));&mut (( * __tmp_37 ) )} } }) ; let _chars: std_basic_string_view_char__std_char_traits_char__  = (( * std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ :: operator_arrow_24 ( LvalueRef::bind(&raw mut r ) , ) ) ).1 ; operator_shl_5 ( LvalueRef ::bind ( _out ) , _chars , ) } ) ).as_ptr() as *mut Stream )  as *mut Stream ),) { (__tmp_36,) => { {(( * __tmp_36 ) ).put((std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ :: has_value ( LvalueRef::bind(& ( * (temporary!(__tmp_38, kv_26 ( &raw mut __tmp_38 , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, c"zz" .as_ptr() ) ;
__v } , ) ) ) ) ) , ) ));&raw mut (( * __tmp_36 ) )} } }  as *mut Stream ),) { (__tmp_35,) => { {(( * __tmp_35 ) ).put((( '\n' as libc::c_char ) ));} } } } ;
}
    }
    object!(j, (Json), |j| {
        temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_44: [ Json ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_43: CxxVector<Json> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: [ (Vec<libc::c_char>, Json) ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_40: CxxInitializerList<(Vec<libc::c_char>, Json)> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___ = ZeroInitialization::zero_init());
        Json::constructor_9(j, ParameterObject::bind(temporary!(__tmp_39, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Json__std_less_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___::constructor_9(&raw mut __tmp_39, ParameterObject::bind(temporary!(__tmp_40 = CxxInitializerList::new(((temporary!(__tmp_41, { ( { temporary!(__tmp_42 = 1 ); pair_construct_29 ( &raw mut (*&raw mut __tmp_41)[0] , & std::mem::transmute(*b"a\0") , RvalueRef ::bind ( & mut __tmp_42 ) , ) } ) ;
( { temporary!(__tmp_43, Constructor::construct((&raw mut __tmp_43), ((& mut (CxxInitializerList::new(((temporary!(__tmp_44, { Json::constructor_3(&raw mut (*&raw mut __tmp_44)[0], true ) ;
Json::constructor_6(&raw mut (*&raw mut __tmp_44)[1], c"x" .as_ptr() ) ;
Json::constructor_2(&raw mut (*&raw mut __tmp_44)[2], std::ptr::null_mut() ) ;
} )  as *const Json )), 3) )).bind_parameter_object(),)) ); pair_construct_30 ( &raw mut (*&raw mut __tmp_41)[1] , & std::mem::transmute(*b"b\0") , RvalueRef ::bind ( & mut __tmp_43 ) , ) } ) ;
} )  as *const (Vec<libc::c_char>, Json) )), 2) )) ) )) )
    });
    object!(k, Json::constructor_10(LvalueRef::bind(&j)));
    {
        temporary!(__tmp_45: Json = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_45, Json::constructor_4(&raw mut __tmp_45, 4.5_f64));
            Json::copy_assign(
                LvalueRef::bind(&raw mut k),
                ParameterObject::bind(&mut __tmp_45),
            )
        })
    };
    {
        temporary!(__tmp_46: Json = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_46,
                Json::constructor_10(&raw mut __tmp_46, LvalueRef::bind(&k))
            );
            Json::copy_assign(
                LvalueRef::bind(&raw mut j),
                ParameterObject::bind(&mut __tmp_46),
            )
        })
    };
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((10_usize),)
    ));
    {
        temporary!(__tmp_47: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_47 = (v).begin());
            temporary!(__tmp_48 = (v).end());
            generate_31(
                ParameterObject::bind(&mut __tmp_47),
                ParameterObject::bind(&mut __tmp_48),
                lambda!(
                    {
                        let n: i32 = 0;
                    },
                    || -> i32 {
                        return {
                            n = ((((n) * (3)) % (7)) + (1));
                            n
                        };
                    }
                ),
            )
        })
    };
    {
        temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_49 = (v).begin());
            temporary!(
                __tmp_50,
                Addition::addition(
                    (&raw mut __tmp_50),
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(5_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_51 = (v).end());
            nth_element_32(
                ParameterObject::bind(&mut __tmp_49),
                ParameterObject::bind(&mut __tmp_50),
                ParameterObject::bind(&mut __tmp_51),
            )
        })
    };
    {
        {
            let mut __tmp_52 = { (*(v).element((5_usize))) };
            (*libcc2rs::cout_unsafe()).put((__tmp_52));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
    {
        temporary!(__tmp_53: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_54: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_53 = (v).begin());
            temporary!(
                __tmp_54,
                Addition::addition(
                    (&raw mut __tmp_54),
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(3_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_55 = (v).end());
            partial_sort_33(
                ParameterObject::bind(&mut __tmp_53),
                ParameterObject::bind(&mut __tmp_54),
                ParameterObject::bind(&mut __tmp_55),
                <std_greater_void_>::default(),
            )
        })
    };
    {
        temporary!(__tmp_60: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_61: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            match (({
                match ((match (({
                    let mut __tmp_59 = { (*(v).element((0_usize))) };
                    {
                        (*libcc2rs::cout_unsafe()).put((__tmp_59));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_58,) => {
                        (*__tmp_58).put((*(v).element((1_usize))));
                        &raw mut (*__tmp_58)
                    }
                } as *mut Stream),)
                {
                    (__tmp_57,) => {
                        (*__tmp_57).put((*(v).element((2_usize))));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_56,) => {
                    (*__tmp_56).put(
                        ({
                            temporary!(__tmp_60 = (v).begin());
                            temporary!(__tmp_61 = (v).end());
                            temporary!(__tmp_62 = (v).begin());
                            inner_product_34(
                                ParameterObject::bind(&mut __tmp_60),
                                ParameterObject::bind(&mut __tmp_61),
                                ParameterObject::bind(&mut __tmp_62),
                                0,
                            )
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"Hello, World".as_ptr()),
        (0..)
            .take_while(|&i| *(c"Hello, World".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_63: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_64: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_63 = RandomAccessIterator::Vec((s).as_mut_ptr()));
                temporary!(
                    __tmp_64 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1))
                );
                temporary!(__tmp_65 = RandomAccessIterator::Vec((s).as_mut_ptr()));
                transform_35(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_63),
                    ParameterObject::bind(&mut __tmp_64),
                    ParameterObject::bind(&mut __tmp_65),
                    FnPtr::<fn(u8) -> i32>::new(|mut c: u8| -> i32 {
                        unsafe {
                            return {
                                let mut __tmp_66 = { (c as i32) };
                                if (0..=255).contains(&(__tmp_66)) {
                                    ((__tmp_66) as u8).to_ascii_uppercase() as i32
                                } else {
                                    (__tmp_66)
                                }
                            };
                        }
                    }),
                )
            });
        }
    };
    {
        temporary!(__tmp_67: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_68: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_67 = RandomAccessIterator::Vec((s).as_mut_ptr()));
                temporary!(
                    __tmp_68,
                    Addition::addition(
                        (&raw mut __tmp_68),
                        (&mut (RandomAccessIterator::Vec((s).as_mut_ptr()))).bind_lvalue_const(),
                        (&(7_isize)).bind_lvalue_const()
                    )
                );
                temporary!(
                    __tmp_69 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1))
                );
                rotate_36(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_67),
                    ParameterObject::bind(&mut __tmp_68),
                    ParameterObject::bind(&mut __tmp_69),
                )
            });
        }
    };
    {
        temporary!(__tmp_71: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&s)));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_70,) => {
                    (*__tmp_70).put(
                        (({
                            temporary!(__tmp_71 = RandomAccessIterator::Vec((s).as_mut_ptr()));
                            temporary!(
                                __tmp_72 =
                                    RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1))
                            );
                            count_if_37(
                                ParameterObject::bind(&mut __tmp_71),
                                ParameterObject::bind(&mut __tmp_72),
                                FnPtr::<fn(libc::c_char) -> bool>::new(
                                    |mut c: libc::c_char| -> bool {
                                        unsafe {
                                            return ((c as i32) == (('L' as libc::c_char) as i32));
                                        }
                                    },
                                ),
                            )
                        }) as i64),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn count_if_37(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut pred: FnPtr<fn(libc::c_char) -> bool>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call(
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char)),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}pub unsafe fn copy_28 ( first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , mut out : std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ , ) -> std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__{
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
            std_ostream_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn copy_n_19(
    mut first: *mut libc::c_char,
    mut n: u64,
    mut out: *mut libc::c_char,
) -> *mut libc::c_char {
    {
        let mut i: u64 = 0_u64;
        'loop_: while ((i) < (n)) {
            'for_body: {
                (*out) = (*first);
                out.prefix_inc();
                first.prefix_inc();
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub unsafe fn transform_35(
    __return: *mut RandomAccessIterator<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    out: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut op: FnPtr<fn(u8) -> i32>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)) = (op.call(
                ((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char)) as u8),
            ) as libc::c_char);
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn generate_31(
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
                gen_.call();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn rotate_36(
    __return: *mut RandomAccessIterator<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    middle: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let middle = (middle.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (middle).bind_lvalue_const())
    {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal((middle).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(write, (RandomAccessIterator<libc::c_char>), |write| {
        Constructor::construct((write), ((first).bind_lvalue_const(),))
    });
    object!(
        next_read,
        (RandomAccessIterator<libc::c_char>),
        |next_read| Constructor::construct((next_read), ((first).bind_lvalue_const(),))
    );
    {
        object!(read, (RandomAccessIterator<libc::c_char>), |read| {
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
                        as *mut libc::c_char)
                        .bind_lvalue(),
                    ((Indirection::indirection((&mut read).bind_lvalue_const())).as_ptr()
                        as *mut libc::c_char)
                        .bind_lvalue(),
                );
                PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
            }
            PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_73: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_75: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_73,
                    Constructor::construct(
                        (&raw mut __tmp_73),
                        ((&mut write).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_74,
                    Constructor::construct(
                        (&raw mut __tmp_74),
                        ((&mut next_read).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_75,
                    Constructor::construct((&raw mut __tmp_75), ((last).bind_lvalue_const(),))
                );
                rotate_36(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_73),
                    ParameterObject::bind(&mut __tmp_74),
                    ParameterObject::bind(&mut __tmp_75),
                )
            });
        }
    };
    Constructor::construct((__return), ((&mut write).bind_rvalue(),));
    return;
}
pub unsafe fn sift_down_38(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
    mut comp: std_greater_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ({
                let _a: *mut i32 = &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(child as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                let _b: *mut i32 = &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                std_greater_void_::operator_call_1_int_ref_int_ref(
                    LvalueRef::bind(&raw const comp),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            let _a: *mut i32 = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *mut i32 = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_greater_void_::operator_call_1_int_ref_int_ref(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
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
pub unsafe fn pop_heap_39(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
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
            temporary!(__tmp_76: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_76,
                    Constructor::construct((&raw mut __tmp_76), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_38(ParameterObject::bind(&mut __tmp_76), _parent, _n, comp)
            })
        };
    }
}
pub unsafe fn make_heap_40(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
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
                temporary!(__tmp_77: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_77,
                        Constructor::construct((&raw mut __tmp_77), ((first).bind_lvalue_const(),))
                    );
                    sift_down_38(
                        ParameterObject::bind(&mut __tmp_77),
                        (i as i64),
                        (n as i64),
                        comp,
                    )
                })
            };
        }
    }
}
pub unsafe fn sort_heap_41(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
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
                temporary!(__tmp_78: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_79: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_78,
                        Constructor::construct((&raw mut __tmp_78), ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_79,
                        Constructor::construct((&raw mut __tmp_79), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_39(
                        ParameterObject::bind(&mut __tmp_78),
                        ParameterObject::bind(&mut __tmp_79),
                        comp,
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn partial_sort_33(
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let middle = (middle.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_80: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_81: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_80,
                Constructor::construct((&raw mut __tmp_80), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_81,
                Constructor::construct((&raw mut __tmp_81), ((middle).bind_lvalue_const(),))
            );
            make_heap_40(
                ParameterObject::bind(&mut __tmp_80),
                ParameterObject::bind(&mut __tmp_81),
                comp,
            )
        })
    };
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((middle).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    let _a: *mut i32 =
                        &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    let _b: *mut i32 =
                        &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_greater_void_::operator_call_1_int_ref_int_ref(
                        LvalueRef::bind(&raw const comp),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                }) {
                    swap(
                        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut i32)
                            .bind_lvalue(),
                        ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut i32)
                            .bind_lvalue(),
                    );
                    {
                        temporary!(__tmp_82: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        ({
                            temporary!(
                                __tmp_82,
                                Constructor::construct(
                                    (&raw mut __tmp_82),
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
                            sift_down_38(ParameterObject::bind(&mut __tmp_82), _parent, _n, comp)
                        })
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_83: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_84: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_83,
                Constructor::construct((&raw mut __tmp_83), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_84,
                Constructor::construct((&raw mut __tmp_84), ((middle).bind_lvalue_const(),))
            );
            sort_heap_41(
                ParameterObject::bind(&mut __tmp_83),
                ParameterObject::bind(&mut __tmp_84),
                comp,
            )
        })
    };
}
pub unsafe fn nth_element_32(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let nth = (nth.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_85: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_86: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_85,
                Constructor::construct((&raw mut __tmp_85), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_86,
                Constructor::construct((&raw mut __tmp_86), ((last).bind_lvalue_const(),))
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
pub unsafe fn accumulate_21(
    __return: *mut Vec<libc::c_char>,
    mut first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    mut last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op: FnPtr<
        fn(
            *mut Vec<libc::c_char>,
            ParameterObject<Vec<libc::c_char>>,
            LvalueRef<Const<Vec<libc::c_char>>>,
        ),
    >,
) {
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while !({
        let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & first ;
        operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            {
                temporary!(__tmp_88: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_87: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_87,
                            ({
                                temporary!(__tmp_88 = std::mem::replace((&mut (*init)), vec![0]));
                                op .call ( &raw mut __tmp_87 , ParameterObject::bind(& mut __tmp_88) , LvalueRef ::bind ( & ( * ((std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , )
                            })
                        )))),
                        vec![0],
                    );
                }
            };
        }
        std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace((&mut (*init)), vec![0]));
    return;
}
pub unsafe fn inner_product_34(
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
pub unsafe fn pair_construct_29(
    __return: *mut (Vec<libc::c_char>, Json),
    first: *const [libc::c_char; 2],
    second: RvalueRef<i32>,
) {
    let second = (second.as_ptr() as *mut i32);
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_89 = { (*first).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_89),
                (0..).take_while(|&i| *(__tmp_89).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        Json::constructor_5(&raw mut (*__return).1, (*second));
    };
    return;
}
pub unsafe fn pair_construct_30(
    __return: *mut (Vec<libc::c_char>, Json),
    first: *const [libc::c_char; 2],
    second: RvalueRef<CxxVector<Json>>,
) {
    let second = (second.as_ptr() as *mut CxxVector<Json>);
    {
        temporary!(__tmp_91: CxxVector<Json> = ZeroInitialization::zero_init());
        {
            (&raw mut (*__return).0).write({
                let mut __tmp_90 = { (*first).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_90),
                    (0..).take_while(|&i| *(__tmp_90).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            Json::constructor_8(
                &raw mut (*__return).1,
                ParameterObject::bind(temporary!(
                    __tmp_91,
                    Constructor::construct((&raw mut __tmp_91), ((second).bind_rvalue(),))
                )),
            );
        }
    };
    return;
}
pub unsafe fn literal_s_20(
    __return: *mut Vec<libc::c_char>,
    mut chars: *const libc::c_char,
    mut n: usize,
) {
    __return.write(
        std::slice::from_raw_parts((chars), (n))
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_construct_7(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = (view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
    let _a1 = (_a1.as_ptr() as *const CxxAllocator<libc::c_char>);
    __return.write(
        std::slice::from_raw_parts(
            (std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))),
            (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn char_traits_eq_2(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_lt_1(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    {
        return ((((*a) as u8) as i32) < (((*b) as u8) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_basic_string_view_char__std_char_traits_char__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: Self = (*a);
                operator_eq_3(_a, (*b))
            }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_basic_string_view_char__std_char_traits_char__
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            ({
                let _a: Self = (*a);
                operator_cmp_4(_a, (*b))
            }),
        ));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Json) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, Json) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Json) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type IndirectionResult = LvalueRef<(libc::c_char, CxxVector<Vec<libc::c_char>>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(libc::c_char, CxxVector<Vec<libc::c_char>>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (libc::c_char, CxxVector<Vec<libc::c_char>>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<Vec<libc::c_char> >>; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Json {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Json::constructor_10(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Json {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Json::constructor_11(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_basic_string_view_char__std_char_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Json___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_char__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl CopyAssignable for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::copy_assign is never defined") } }
impl MoveAssignable for std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_optional_std_pair_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Doc_Impl__std_default_delete_Doc_Impl__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_0);
    std::cell::LazyCell::force(&*&raw const alive_22);
    std::cell::LazyCell::force(&*&raw const alive_23);
}
