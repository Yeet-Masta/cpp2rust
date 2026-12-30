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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_tree_iterator_int__true_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this =
            (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =
            (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__);
        let mut position: std___cpp2rust_tree_iterator_int__true_ = (*this).base_;
        std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(&raw mut position));
        return LvalueRef::bind(
            &(*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *const i32)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__> {
        let this =
            (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__);
        std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_tree_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_P__true__ {
    base_: std___cpp2rust_tree_iterator_P__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_P__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_P__true__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *const P;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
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
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__);
    let b = (b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__);
    return {
        temporary!(__tmp_0: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0 = std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::base(
                    LvalueRef::bind(&raw const (*a)),
                )
            );
            temporary!(
                __tmp_1 = std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::base(
                    LvalueRef::bind(&raw const (*b)),
                )
            );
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
pub struct std_less_P_ {
    __empty: u8,
}
impl std_less_P_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<P>>,
        b: LvalueRef<Const<P>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_P_);
        let a = (a.as_ptr() as *const P);
        let b = (b.as_ptr() as *const P);
        return P::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const i32);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const Vec<libc::c_char>);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_P_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_P_ {
    pub unsafe fn key(value: LvalueRef<Const<P>>) -> LvalueRef<Const<P>> {
        let value = (value.as_ptr() as *const P);
        return LvalueRef::bind(value);
    }
}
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_>,
    ) {
        let other =
            (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_);
        (&raw mut (*this).__node_).write((*other).__node_);
        (*other).__node_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_>,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_);
        let other =
            (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_);
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*other).__node_;
        (*other).__node_ = std::ptr::null_mut();
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).__node_ = node;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_);
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_ {
                __node_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__
{
    pub __node_: *mut std___cpp2rust_tree_node_std_basic_string_char__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ ); let mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_ {
    pub __node_: *mut std___cpp2rust_tree_node_P_,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_>,
    ) {
        let other =
            (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_);
        (&raw mut (*this).__node_).write((*other).__node_);
        (*other).__node_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_>,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_);
        let other =
            (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_);
        let mut node: *mut std___cpp2rust_tree_node_P_ = (*other).__node_;
        (*other).__node_ = std::ptr::null_mut();
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).__node_ = node;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_);
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_ {
                __node_: std::ptr::null_mut(),
            }
        }
    }
}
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
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___ { pub position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___ { position : <std___cpp2rust_tree_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__
{
    pub position: std___cpp2rust_tree_iterator_P__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__ { position : <std___cpp2rust_tree_iterator_P__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P_ >::default() , } } } }
pub unsafe fn __cpp2rust_equal_2(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    let b = (b.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    let mut i : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_2: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &i;
            temporary!(__tmp_2 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &j;
            temporary!(__tmp_3 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        })
    } {
        if !((*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            == (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32)))
        {
            return false;
        }
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_4: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &i;
            temporary!(__tmp_4 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &j;
            temporary!(__tmp_5 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        })
    };
}
pub unsafe fn __cpp2rust_less_4(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    let b = (b.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    let mut i : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_6: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &i;
            temporary!(__tmp_6 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &j;
            temporary!(__tmp_7 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        })
    } {
        if ((*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32)))
        {
            return true;
        }
        if ((*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const j,
        )))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const i,
            )))
            .as_ptr() as *const i32)))
        {
            return false;
        }
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_8: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &i;
            temporary!(__tmp_8 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &j;
            temporary!(__tmp_9 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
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
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_int_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_int_) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_int_> for std___cpp2rust_tree_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_tree_link) -> *mut std___cpp2rust_tree_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_tree_node_int_, __base)
            as *mut std___cpp2rust_tree_node_int_)
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(std::mem::replace((&mut (*args)), vec![0]));
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: *const [libc::c_char; 2]) {
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write({
            let mut __tmp_10 = { (*args).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_10),
                (0..).take_while(|&i| *(__tmp_10).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tree_node_std_basic_string_char__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_basic_string_char__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_basic_string_char__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_basic_string_char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_basic_string_char__)
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_basic_string_char__);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
impl std___cpp2rust_tree_node_P_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<P>) {
        let args = (args.as_ptr() as *mut P);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_tree_node_P_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<P>>) {
        let args = (args.as_ptr() as *const P);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_P_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: P,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_P_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_P_) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_P_> for std___cpp2rust_tree_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_tree_link) -> *mut std___cpp2rust_tree_node_P_ {
        (derived_ptr!(__p, std___cpp2rust_tree_node_P_, __base) as *mut std___cpp2rust_tree_node_P_)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(i32, Vec<libc::c_char>)>) {
        let args = (args.as_ptr() as *mut (i32, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, *const libc::c_char)>) {
        let args = (args.as_ptr() as *mut (i32, *const libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args_0: RvalueRef<i32>,
        args_1: *const [libc::c_char; 2],
    ) {
        let args_0 = (args_0.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((
            (*args_0),
            ({
                let mut __tmp_11 = { (*args_1).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_11),
                    (0..).take_while(|&i| *(__tmp_11).add(i) != 0).count() + 1,
                )
                .to_vec()
            }),
        ));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_4(
        this: *mut Self,
        args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
    ) {
        let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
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
pub unsafe fn __cpp2rust_tree_next_5(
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
pub unsafe fn __cpp2rust_tree_previous_6(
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
pub unsafe fn __cpp2rust_tree_replace_7(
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
pub unsafe fn __cpp2rust_tree_rotate_left_8(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_7(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_9(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_7(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_10(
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
                __cpp2rust_tree_rotate_left_8(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_9(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_9(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_8(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_11(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_12(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_5(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_6(link);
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
        __cpp2rust_tree_replace_7(header, link, child);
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
            __cpp2rust_tree_replace_7(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_7(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_11((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_8(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_11(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_11(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_11(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_9(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_8(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_9(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_11(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_11(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_11(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_8(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_9(header, parent);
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
pub struct std___cpp2rust_tree_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_);
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_);
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_);
        (*this).__link_ = __cpp2rust_tree_previous_6((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_int__true_ {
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
pub struct std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_);
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_);
        let mut old: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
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
pub struct std___cpp2rust_tree_iterator_P__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_P__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<P>> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_P__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_P_, __base)
                as *mut std___cpp2rust_tree_node_P_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_P__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_P__true_);
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_P__true_);
        let mut old: std___cpp2rust_tree_iterator_P__true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_P__true_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *const P;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_P__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_P__true_ {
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
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_5((*this).__link_);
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
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_13(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_14(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_P__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_P__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_P__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_P__true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_15(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_);
    return (((*a).__link_) != ((*b).__link_));
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        first: ParameterObject<RandomAccessIterator<i32>>,
        last: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
        let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write(<std_less_int_>::default());
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__reset(
            LvalueRef::bind(this),
        );
        {
            temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_12,
                    Constructor::construct((&raw mut __tmp_12), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_13,
                    Constructor::construct((&raw mut __tmp_13), ((last).bind_lvalue_const(),))
                );
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: insert_37_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_12) , ParameterObject::bind(& mut __tmp_13) , )
            })
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ {
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ {
    pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write(<std_less_int_>::default());
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__reset(
            LvalueRef::bind(this),
        );
        ({
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: insert_37_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
            >,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write((*other).compare_);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__reset(
            LvalueRef::bind(this),
        );
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
        >,
    ) {
        let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        (&raw mut (*this).header_).write((*other).header_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).compare_).write((*other).compare_);
        (*other).header_ = (Box::leak(Box::<std___cpp2rust_tree_link>::new(
            <std___cpp2rust_tree_link>::default(),
        )) as *mut std___cpp2rust_tree_link);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__reset(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn operator_assign_12(
        this: LvalueRef<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
    ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_>
    {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::clear(
            LvalueRef::bind(this),
        );
        ({
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: insert_37_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , )
        });
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn begin_13(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).header_).left,
            );
            __v
        };
    }
    pub unsafe fn begin_14(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).header_).left,
            );
            __v
        };
    }
    pub unsafe fn end_16(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn end_17(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn rbegin_19(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn rend_22(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        return (*this).size_;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , )
        });
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__reset(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
        >,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        swap(
            (&mut (*this).header_).bind_lvalue(),
            (&mut (*other).header_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            (&mut (*this).compare_).bind_lvalue(),
            (&mut (*other).compare_).bind_lvalue(),
        );
    }
    pub unsafe fn insert_33(
        this: LvalueRef<Self>,
        __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool),
        value: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let value = (value.as_ptr() as *mut i32);
        {
            let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
            if (parent).is_null() {
                __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ), (false )) ) ;
                return;
            }
            __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __attach ( LvalueRef::bind(this ) , parent , { let __p: *mut std___cpp2rust_tree_node_int_  = Box::leak(Box::new(<std___cpp2rust_tree_node_int_ >::zero_init())); std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(value )) ;
__p } , ) ), (true )) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn erase_41(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_tree_iterator_int__true_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let mut next: *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_5(position.__link_);
        {
            let __p = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_42(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_tree_iterator_int__true_,
        mut last: std___cpp2rust_tree_iterator_int__true_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        if {
            temporary!(__tmp_14: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
            temporary!(__tmp_15: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first;
                temporary!(__tmp_14 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(this ) , ) );
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_14))
            }) && ({
                let _a: *const std___cpp2rust_tree_iterator_int__true_ = &last;
                temporary!(__tmp_15 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) );
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_15))
            })
        } {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
            return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
        }
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            MoveAssignable::move_assign((& mut first ).bind_lvalue(), (& mut (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: erase_41 ( LvalueRef::bind(this ) , first , ) )).bind_rvalue()).as_ptr() ;
        }
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn erase_43(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> usize {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        object!(
            range,
            ((
                std___cpp2rust_tree_iterator_int__true_,
                std___cpp2rust_tree_iterator_int__true_
            )),
            |range| {
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: equal_range_57 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , )
            }
        );
        let mut old_size: usize = (*this).size_;
        ({
            let _first: std___cpp2rust_tree_iterator_int__true_ = (range).0;
            let _last: std___cpp2rust_tree_iterator_int__true_ = (range).1;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: erase_42 ( LvalueRef::bind(this ) , _first , _last , )
        });
        return (old_size).wrapping_sub((*this).size_);
    }
    pub unsafe fn find_49(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __find_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    pub unsafe fn lower_bound_53(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    pub unsafe fn upper_bound_55(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    pub unsafe fn equal_range_57(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_int__true_,
            std___cpp2rust_tree_iterator_int__true_,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
        return;
    }
    pub unsafe fn __detach(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_int_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        __cpp2rust_tree_erase_12((*this).header_, link);
        (*this).size_.prefix_dec();
        return (derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
            as *mut std___cpp2rust_tree_node_int_);
    }
    unsafe fn __key(mut link: *const std___cpp2rust_tree_link) -> LvalueRef<Const<i32>> {
        return LvalueRef::bind(
            ((std___cpp2rust_key_of_set_int_::key(LvalueRef::bind(
                &(*(derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
                    as *const std___cpp2rust_tree_node_int_))
                    .value,
            )))
            .as_ptr() as *const i32),
        );
    }
    unsafe fn __unique_parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        let mut parent: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        let mut left: bool = true;
        'loop_: while !((link).is_null()) {
            parent = link;
            left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
            link = if left { (*link).left } else { (*link).right };
        }
        let mut previous: *mut std___cpp2rust_tree_link = parent;
        if left {
            if ((parent) == ((*(*this).header_).left)) {
                return parent;
            }
            previous = __cpp2rust_tree_previous_6(parent);
        }
        return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
    }
    unsafe fn __attach(
        this: LvalueRef<Self>,
        mut parent: *mut std___cpp2rust_tree_link,
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
        __cpp2rust_tree_insert_10(
            (*this).header_,
            parent,
            left,
            (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
        );
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
            );
            __v
        };
    }
    unsafe fn __insert_node(
        this: LvalueRef<Self>,
        __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool),
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        {
            let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
            if (parent).is_null() {
                let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
                {
                    let __p = node;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                __return.write(((position), (false)));
                return;
            }
            __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __insert_hint(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_int__true_,
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        {
            return {
                temporary!(__tmp_16: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());
                ((*temporary!(__tmp_16, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_16 , node , ) ) ) ).0
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        (*(*this).header_).parent = std::ptr::null_mut();
        (*(*this).header_).left = (*this).header_;
        (*(*this).header_).right = (*this).header_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __destroy(this: LvalueRef<Self>, mut link: *mut std___cpp2rust_tree_link) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        'loop_: while !((link).is_null()) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
            let mut left: *mut std___cpp2rust_tree_link = (*link).left;
            {
                let __p = (derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
                    as *mut std___cpp2rust_tree_node_int_);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            link = left;
        }
    }
    unsafe fn __copy(
        mut from: *const std___cpp2rust_tree_link,
        mut parent: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_link {
        let mut top: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
        'loop_: while !((from).is_null()) {
            let mut link: *mut std___cpp2rust_tree_link = (base_ptr!(
                {
                    let __p: *mut std___cpp2rust_tree_node_int_ =
                        Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
                    std___cpp2rust_tree_node_int_::constructor_1_1(
                        __p,
                        LvalueRef::bind(
                            &(*(derived_ptr!(from, std___cpp2rust_tree_node_int_, __base)
                                as *const std___cpp2rust_tree_node_int_))
                                .value,
                        ),
                    );
                    __p
                },
                __base
            )
                as *mut std___cpp2rust_tree_link);
            (*link).red = (*from).red;
            (*link).parent = parent;
            if (top).is_null() {
                top = link;
            } else {
                (*parent).left = link;
            }
            ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
            parent = link;
            from = ((*from).left).cast_const();
        }
        return top;
    }
    unsafe fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
            >,
        >,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        if (((*other).size_) == (0_usize)) {
            return;
        }
        (*(*this).header_).parent = ({
            let _from: *const std___cpp2rust_tree_link = ((*(*other).header_).parent).cast_const();
            let _parent: *mut std___cpp2rust_tree_link = (*this).header_;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__copy ( _from , _parent , )
        });
        (*(*this).header_).left = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).left).left).is_null()) {
            (*(*this).header_).left = (*(*(*this).header_).left).left;
        }
        (*(*this).header_).right = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).right).right).is_null()) {
            (*(*this).header_).right = (*(*(*this).header_).right).right;
        }
        (*this).size_ = (*other).size_;
    }
    pub unsafe fn insert_37_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        'loop_: while ((first) != (last)) {
            ({
                let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_int_  = Box::leak(Box::new(<std___cpp2rust_tree_node_int_ >::zero_init())); std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(& ( * first ) )) ;
__p } , )
            });
            first.prefix_inc();
        }
    }
    pub unsafe fn insert_37_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<i32>>,
        last: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
        let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            ({
                let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_int_  = Box::leak(Box::new(<std___cpp2rust_tree_node_int_ >::zero_init())); std___cpp2rust_tree_node_int_::constructor_1_3(__p, LvalueRef::bind(& mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) )) ;
__p } , )
            });
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
    }
    unsafe fn __lower_bound_71_int(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        let mut bound: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
}
        }
        return bound;
    }
    unsafe fn __upper_bound_72_int(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        let mut bound: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
}
        }
        return bound;
    }
    unsafe fn __find_73_int(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let key = (key.as_ptr() as *const i32);
        let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
        return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
    }
}
impl Destructible
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this ) , _link , )
        });
        {
            let __p = (*this).header_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
            >,
        >,
    ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        if (((this).cast_const()) != (other)) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
            (*this).compare_ = (*other).compare_;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
        >,
    ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ );
        if ((this) != (other)) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
            let mut header: *mut std___cpp2rust_tree_link = (*this).header_;
            (*this).header_ = (*other).header_;
            (*this).size_ = (*other).size_;
            (*other).header_ = header;
            (*other).size_ = 0_usize;
            (*this).compare_ = (*other).compare_;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
}
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_33 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(this ) , parent , { let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_basic_string_char__ >::zero_init())); std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_1(__p, RvalueRef::bind(value )) ;
__p } , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __count_74_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} pub unsafe fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_6 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_10 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
{ let __p = node ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *mut std___cpp2rust_tree_node_std_basic_string_char__ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = left ;
} } unsafe fn __copy ( mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_basic_string_char__ >::zero_init())); std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_3(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn emplace_39_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , args : *const [ libc::c_char ; 2] , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __insert_node ( LvalueRef::bind(this ) , __return , { let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_basic_string_char__ >::zero_init())); std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_2(__p, args ) ;
__p } , ) ;
return ;
;
} unsafe fn __lower_bound_71_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __count_74_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut last : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __upper_bound_72_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
'loop_: while ( ( link ) != ( last ) ) { 'for_body: { count .prefix_inc() ;
} link = __cpp2rust_tree_next_5 ( link , ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ {
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_P_,
}
impl std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write(<std_less_P_>::default());
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__reset(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write((*other).compare_);
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__reset(
            LvalueRef::bind(this),
        );
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__copy_from(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_,
        >,
    ) {
        let other = (other.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        (&raw mut (*this).header_).write((*other).header_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).compare_).write((*other).compare_);
        (*other).header_ = (Box::leak(Box::<std___cpp2rust_tree_link>::new(
            <std___cpp2rust_tree_link>::default(),
        )) as *mut std___cpp2rust_tree_link);
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__reset(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn begin_13(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        return {
            let mut __v: std___cpp2rust_tree_iterator_P__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_P__true_::constructor_2(
                &raw mut __v,
                (*(*this).header_).left,
            );
            __v
        };
    }
    pub unsafe fn end_16(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        return {
            let mut __v: std___cpp2rust_tree_iterator_P__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_P__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__destroy(
                LvalueRef::bind(this),
                _link,
            )
        });
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__reset(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn insert_33(
        this: LvalueRef<Self>,
        __return: *mut (std___cpp2rust_tree_iterator_P__true_, bool),
        value: RvalueRef<P>,
    ) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let value = (value.as_ptr() as *mut P);
        {
            let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const P ) ) , ) ;
            if (parent).is_null() {
                __return .write ( ((std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const P ) ) , ) ), (false )) ) ;
                return;
            }
            __return .write ( ((std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ :: __attach ( LvalueRef::bind(this ) , parent , { let __p: *mut std___cpp2rust_tree_node_P_  = Box::leak(Box::new(<std___cpp2rust_tree_node_P_ >::zero_init())); std___cpp2rust_tree_node_P_::constructor_1_1(__p, RvalueRef::bind(value )) ;
__p } , ) ), (true )) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn lower_bound_53(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<P>>,
    ) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let key = (key.as_ptr() as *const P);
        return {
            let mut __v: std___cpp2rust_tree_iterator_P__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_P__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ :: __lower_bound_71_struct_P ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    unsafe fn __key(mut link: *const std___cpp2rust_tree_link) -> LvalueRef<Const<P>> {
        return LvalueRef::bind(
            ((std___cpp2rust_key_of_set_P_::key(LvalueRef::bind(
                &(*(derived_ptr!(link, std___cpp2rust_tree_node_P_, __base)
                    as *const std___cpp2rust_tree_node_P_))
                    .value,
            )))
            .as_ptr() as *const P),
        );
    }
    unsafe fn __unique_parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<P>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let key = (key.as_ptr() as *const P);
        let mut parent: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        let mut left: bool = true;
        'loop_: while !((link).is_null()) {
            parent = link;
            left = std_less_P_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const P ) ) , ) ;
            link = if left { (*link).left } else { (*link).right };
        }
        let mut previous: *mut std___cpp2rust_tree_link = parent;
        if left {
            if ((parent) == ((*(*this).header_).left)) {
                return parent;
            }
            previous = __cpp2rust_tree_previous_6(parent);
        }
        return if std_less_P_::operator_call(
            LvalueRef::bind(&raw const (*this).compare_),
            LvalueRef::bind(
                ((std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__key(
                    (previous).cast_const(),
                ))
                .as_ptr() as *const P),
            ),
            LvalueRef::bind(key),
        ) {
            parent
        } else {
            std::ptr::null_mut()
        };
    }
    unsafe fn __attach(
        this: LvalueRef<Self>,
        mut parent: *mut std___cpp2rust_tree_link,
        mut node: *mut std___cpp2rust_tree_node_P_,
    ) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_P_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const P ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const P ) ) , ) ) ;
        __cpp2rust_tree_insert_10(
            (*this).header_,
            parent,
            left,
            (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
        );
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_tree_iterator_P__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_P__true_::constructor_2(
                &raw mut __v,
                (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
            );
            __v
        };
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        (*(*this).header_).parent = std::ptr::null_mut();
        (*(*this).header_).left = (*this).header_;
        (*(*this).header_).right = (*this).header_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __destroy(this: LvalueRef<Self>, mut link: *mut std___cpp2rust_tree_link) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        'loop_: while !((link).is_null()) {
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__destroy(
                LvalueRef::bind(this),
                (*link).right,
            );
            let mut left: *mut std___cpp2rust_tree_link = (*link).left;
            {
                let __p = (derived_ptr!(link, std___cpp2rust_tree_node_P_, __base)
                    as *mut std___cpp2rust_tree_node_P_);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            link = left;
        }
    }
    unsafe fn __copy(
        mut from: *const std___cpp2rust_tree_link,
        mut parent: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_link {
        let mut top: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
        'loop_: while !((from).is_null()) {
            let mut link: *mut std___cpp2rust_tree_link = (base_ptr!(
                {
                    let __p: *mut std___cpp2rust_tree_node_P_ =
                        Box::leak(Box::new(<std___cpp2rust_tree_node_P_>::zero_init()));
                    std___cpp2rust_tree_node_P_::constructor_1_2(
                        __p,
                        LvalueRef::bind(
                            &(*(derived_ptr!(from, std___cpp2rust_tree_node_P_, __base)
                                as *const std___cpp2rust_tree_node_P_))
                                .value,
                        ),
                    );
                    __p
                },
                __base
            )
                as *mut std___cpp2rust_tree_link);
            (*link).red = (*from).red;
            (*link).parent = parent;
            if (top).is_null() {
                top = link;
            } else {
                (*parent).left = link;
            }
            (*link).right =
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__copy(
                    ((*from).right).cast_const(),
                    link,
                );
            parent = link;
            from = ((*from).left).cast_const();
        }
        return top;
    }
    unsafe fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_>,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        if (((*other).size_) == (0_usize)) {
            return;
        }
        (*(*this).header_).parent = ({
            let _from: *const std___cpp2rust_tree_link = ((*(*other).header_).parent).cast_const();
            let _parent: *mut std___cpp2rust_tree_link = (*this).header_;
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__copy(
                _from, _parent,
            )
        });
        (*(*this).header_).left = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).left).left).is_null()) {
            (*(*this).header_).left = (*(*(*this).header_).left).left;
        }
        (*(*this).header_).right = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).right).right).is_null()) {
            (*(*this).header_).right = (*(*(*this).header_).right).right;
        }
        (*this).size_ = (*other).size_;
    }
    unsafe fn __lower_bound_71_struct_P(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<P>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let key = (key.as_ptr() as *const P);
        let mut bound: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            if ! ( std_less_P_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const P ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
}
        }
        return bound;
    }
}
impl Destructible for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__destroy(
                LvalueRef::bind(this),
                _link,
            )
        });
        {
            let __p = (*this).header_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_>,
        >,
    ) -> LvalueRef<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        if (((this).cast_const()) != (other)) {
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::clear(
                LvalueRef::bind(this),
            );
            (*this).compare_ = (*other).compare_;
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::__copy_from(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_,
        >,
    ) -> LvalueRef<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        let other = (other.as_ptr()
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_);
        if ((this) != (other)) {
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::clear(
                LvalueRef::bind(this),
            );
            let mut header: *mut std___cpp2rust_tree_link = (*this).header_;
            (*this).header_ = (*other).header_;
            (*this).size_ = (*other).size_;
            (*other).header_ = header;
            (*other).size_ = 0_usize;
            (*this).compare_ = (*other).compare_;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ {
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: Rev,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ {
    pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write(<Rev>::default());
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__reset(
            LvalueRef::bind(this),
        );
        ({
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: insert_37_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write((*other).compare_);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__reset(
            LvalueRef::bind(this),
        );
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__copy_from(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_>,
    ) {
        let other = (other.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        (&raw mut (*this).header_).write((*other).header_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).compare_).write((*other).compare_);
        (*other).header_ = (Box::leak(Box::<std___cpp2rust_tree_link>::new(
            <std___cpp2rust_tree_link>::default(),
        )) as *mut std___cpp2rust_tree_link);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__reset(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn begin_14(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).header_).left,
            );
            __v
        };
    }
    pub unsafe fn end_16(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn end_17(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        return (*this).size_;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__destroy(
                LvalueRef::bind(this),
                _link,
            )
        });
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__reset(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn lower_bound_53(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        let key = (key.as_ptr() as *const i32);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    unsafe fn __key(mut link: *const std___cpp2rust_tree_link) -> LvalueRef<Const<i32>> {
        return LvalueRef::bind(
            ((std___cpp2rust_key_of_set_int_::key(LvalueRef::bind(
                &(*(derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
                    as *const std___cpp2rust_tree_node_int_))
                    .value,
            )))
            .as_ptr() as *const i32),
        );
    }
    unsafe fn __unique_parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        let key = (key.as_ptr() as *const i32);
        let mut parent: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        let mut left: bool = true;
        'loop_: while !((link).is_null()) {
            parent = link;
            left = Rev::operator_call(
                LvalueRef::bind(&raw const (*this).compare_),
                (*key),
                (*((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__key(
                    (link).cast_const(),
                ))
                .as_ptr() as *const i32)),
            );
            link = if left { (*link).left } else { (*link).right };
        }
        let mut previous: *mut std___cpp2rust_tree_link = parent;
        if left {
            if ((parent) == ((*(*this).header_).left)) {
                return parent;
            }
            previous = __cpp2rust_tree_previous_6(parent);
        }
        return if Rev::operator_call(
            LvalueRef::bind(&raw const (*this).compare_),
            (*((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__key(
                (previous).cast_const(),
            ))
            .as_ptr() as *const i32)),
            (*key),
        ) {
            parent
        } else {
            std::ptr::null_mut()
        };
    }
    unsafe fn __attach(
        this: LvalueRef<Self>,
        mut parent: *mut std___cpp2rust_tree_link,
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        let mut left: bool = ((parent) == ((*this).header_))
            || (Rev::operator_call(
                LvalueRef::bind(&raw const (*this).compare_),
                (*((std___cpp2rust_key_of_set_int_::key(LvalueRef::bind(&(*node).value))).as_ptr()
                    as *const i32)),
                (*((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__key(
                    (parent).cast_const(),
                ))
                .as_ptr() as *const i32)),
            ));
        __cpp2rust_tree_insert_10(
            (*this).header_,
            parent,
            left,
            (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
        );
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
            );
            __v
        };
    }
    unsafe fn __insert_node(
        this: LvalueRef<Self>,
        __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool),
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        {
            let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: __unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
            if (parent).is_null() {
                let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
                {
                    let __p = node;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                __return.write(((position), (false)));
                return;
            }
            __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: __attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __insert_hint(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_int__true_,
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        {
            return {
                temporary!(__tmp_17: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());
                ((*temporary!(__tmp_17, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: __insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_17 , node , ) ) ) ).0
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        (*(*this).header_).parent = std::ptr::null_mut();
        (*(*this).header_).left = (*this).header_;
        (*(*this).header_).right = (*this).header_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __destroy(this: LvalueRef<Self>, mut link: *mut std___cpp2rust_tree_link) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        'loop_: while !((link).is_null()) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__destroy(
                LvalueRef::bind(this),
                (*link).right,
            );
            let mut left: *mut std___cpp2rust_tree_link = (*link).left;
            {
                let __p = (derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
                    as *mut std___cpp2rust_tree_node_int_);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            link = left;
        }
    }
    unsafe fn __copy(
        mut from: *const std___cpp2rust_tree_link,
        mut parent: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_link {
        let mut top: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
        'loop_: while !((from).is_null()) {
            let mut link: *mut std___cpp2rust_tree_link = (base_ptr!(
                {
                    let __p: *mut std___cpp2rust_tree_node_int_ =
                        Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
                    std___cpp2rust_tree_node_int_::constructor_1_1(
                        __p,
                        LvalueRef::bind(
                            &(*(derived_ptr!(from, std___cpp2rust_tree_node_int_, __base)
                                as *const std___cpp2rust_tree_node_int_))
                                .value,
                        ),
                    );
                    __p
                },
                __base
            )
                as *mut std___cpp2rust_tree_link);
            (*link).red = (*from).red;
            (*link).parent = parent;
            if (top).is_null() {
                top = link;
            } else {
                (*parent).left = link;
            }
            (*link).right =
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__copy(
                    ((*from).right).cast_const(),
                    link,
                );
            parent = link;
            from = ((*from).left).cast_const();
        }
        return top;
    }
    unsafe fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_>,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        if (((*other).size_) == (0_usize)) {
            return;
        }
        (*(*this).header_).parent = ({
            let _from: *const std___cpp2rust_tree_link = ((*(*other).header_).parent).cast_const();
            let _parent: *mut std___cpp2rust_tree_link = (*this).header_;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__copy(
                _from, _parent,
            )
        });
        (*(*this).header_).left = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).left).left).is_null()) {
            (*(*this).header_).left = (*(*(*this).header_).left).left;
        }
        (*(*this).header_).right = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).right).right).is_null()) {
            (*(*this).header_).right = (*(*(*this).header_).right).right;
        }
        (*this).size_ = (*other).size_;
    }
    pub unsafe fn insert_37_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        'loop_: while ((first) != (last)) {
            ({
                let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: end_16 ( LvalueRef::bind(this ) , ) ;
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_int_  = Box::leak(Box::new(<std___cpp2rust_tree_node_int_ >::zero_init())); std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(& ( * first ) )) ;
__p } , )
            });
            first.prefix_inc();
        }
    }
    unsafe fn __lower_bound_71_int(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        let key = (key.as_ptr() as *const i32);
        let mut bound: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            if !(Rev::operator_call(
                LvalueRef::bind(&raw const (*this).compare_),
                (*((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__key(
                    (link).cast_const(),
                ))
                .as_ptr() as *const i32)),
                (*key),
            )) {
                bound = link;
                link = (*link).left;
            } else {
                link = (*link).right;
            }
        }
        return bound;
    }
}
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__destroy(
                LvalueRef::bind(this),
                _link,
            )
        });
        {
            let __p = (*this).header_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_>,
        >,
    ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        if (((this).cast_const()) != (other)) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::clear(
                LvalueRef::bind(this),
            );
            (*this).compare_ = (*other).compare_;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::__copy_from(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_>,
    ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        let other = (other.as_ptr()
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_);
        if ((this) != (other)) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::clear(
                LvalueRef::bind(this),
            );
            let mut header: *mut std___cpp2rust_tree_link = (*this).header_;
            (*this).header_ = (*other).header_;
            (*this).size_ = (*other).size_;
            (*other).header_ = header;
            (*other).size_ = 0_usize;
            (*this).compare_ = (*other).compare_;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ {
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ {
    pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write(<std_less_int_>::default());
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __reset ( LvalueRef::bind(this ) , ) ;
        ({
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: insert_37_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
            >,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        (&raw mut (*this).header_).write(
            (Box::leak(Box::<std___cpp2rust_tree_link>::new(
                <std___cpp2rust_tree_link>::default(),
            )) as *mut std___cpp2rust_tree_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).compare_).write((*other).compare_);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __reset ( LvalueRef::bind(this ) , ) ;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
        >,
    ) {
        let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        (&raw mut (*this).header_).write((*other).header_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).compare_).write((*other).compare_);
        (*other).header_ = (Box::leak(Box::<std___cpp2rust_tree_link>::new(
            <std___cpp2rust_tree_link>::default(),
        )) as *mut std___cpp2rust_tree_link);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
    }
    pub unsafe fn begin_13(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).header_).left,
            );
            __v
        };
    }
    pub unsafe fn begin_14(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).header_).left,
            );
            __v
        };
    }
    pub unsafe fn end_16(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn end_17(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (*this).header_);
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        return (*this).size_;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __destroy ( LvalueRef::bind(this ) , _link , )
        });
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __reset ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn insert_33(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let value = (value.as_ptr() as *mut i32);
        {
            return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_tree_node_int_  = Box::leak(Box::new(<std___cpp2rust_tree_node_int_ >::zero_init())); std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(value )) ;
__p } , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn erase_41(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_tree_iterator_int__true_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let mut next: *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_5(position.__link_);
        {
            let __p = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_42(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_tree_iterator_int__true_,
        mut last: std___cpp2rust_tree_iterator_int__true_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        if {
            temporary!(__tmp_18: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
            temporary!(__tmp_19: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first;
                temporary!(__tmp_18 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: begin_13 ( LvalueRef::bind(this ) , ) );
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_18))
            }) && ({
                let _a: *const std___cpp2rust_tree_iterator_int__true_ = &last;
                temporary!(__tmp_19 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: end_16 ( LvalueRef::bind(this ) , ) );
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_19))
            })
        } {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: clear ( LvalueRef::bind(this ) , ) ;
            return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: end_16 ( LvalueRef::bind(this ) , ) ;
        }
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            MoveAssignable::move_assign((& mut first ).bind_lvalue(), (& mut (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: erase_41 ( LvalueRef::bind(this ) , first , ) )).bind_rvalue()).as_ptr() ;
        }
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn erase_43(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> usize {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let key = (key.as_ptr() as *const i32);
        object!(
            range,
            ((
                std___cpp2rust_tree_iterator_int__true_,
                std___cpp2rust_tree_iterator_int__true_
            )),
            |range| {
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: equal_range_57 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , )
            }
        );
        let mut old_size: usize = (*this).size_;
        ({
            let _first: std___cpp2rust_tree_iterator_int__true_ = (range).0;
            let _last: std___cpp2rust_tree_iterator_int__true_ = (range).1;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: erase_42 ( LvalueRef::bind(this ) , _first , _last , )
        });
        return (old_size).wrapping_sub((*this).size_);
    }
    pub unsafe fn lower_bound_53(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let key = (key.as_ptr() as *const i32);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    pub unsafe fn upper_bound_55(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let key = (key.as_ptr() as *const i32);
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __upper_bound_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
            __v
        };
    }
    pub unsafe fn equal_range_57(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_int__true_,
            std___cpp2rust_tree_iterator_int__true_,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let key = (key.as_ptr() as *const i32);
        __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: lower_bound_53 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: upper_bound_55 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
        return;
    }
    pub unsafe fn __detach(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_int_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        __cpp2rust_tree_erase_12((*this).header_, link);
        (*this).size_.prefix_dec();
        return (derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
            as *mut std___cpp2rust_tree_node_int_);
    }
    unsafe fn __key(mut link: *const std___cpp2rust_tree_link) -> LvalueRef<Const<i32>> {
        return LvalueRef::bind(
            ((std___cpp2rust_key_of_set_int_::key(LvalueRef::bind(
                &(*(derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
                    as *const std___cpp2rust_tree_node_int_))
                    .value,
            )))
            .as_ptr() as *const i32),
        );
    }
    unsafe fn __parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let key = (key.as_ptr() as *const i32);
        let mut parent: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            parent = link;
            link = if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { ( * link ) . left } else { ( * link ) . right } ;
        }
        return parent;
    }
    unsafe fn __attach(
        this: LvalueRef<Self>,
        mut parent: *mut std___cpp2rust_tree_link,
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
        __cpp2rust_tree_insert_10(
            (*this).header_,
            parent,
            left,
            (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
        );
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                &raw mut __v,
                (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
            );
            __v
        };
    }
    unsafe fn __insert_node(
        this: LvalueRef<Self>,
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        {
            return ({
                let _parent: *mut std___cpp2rust_tree_link  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
                let _node: *mut std___cpp2rust_tree_node_int_ = node;
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __attach ( LvalueRef::bind(this ) , _parent , _node , )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __insert_hint(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_int__true_,
        mut node: *mut std___cpp2rust_tree_node_int_,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        {
            let key: *const i32 =
                ((std___cpp2rust_key_of_set_int_::key(LvalueRef::bind(&(*node).value))).as_ptr()
                    as *const i32);
            let mut next: *mut std___cpp2rust_tree_link = hint.__link_;
            if ( ( ( next ) != ( ( * this ) . header_ ) ) ) && ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__key ( ( next ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { next = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __lower_bound_71_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
} else if ( ( ( next ) != ( ( * ( * this ) . header_ ) . left ) ) ) && ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__key ( ( __cpp2rust_tree_previous_6 ( next , ) ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { next = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __upper_bound_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
}
            let mut left: bool = if ((next) == ((*this).header_)) {
                (((*this).size_) == (0_usize))
            } else {
                ((*next).left).is_null()
            };
            ({
                let _parent: *mut std___cpp2rust_tree_link = if left {
                    next
                } else {
                    __cpp2rust_tree_previous_6(next)
                };
                let _left: bool = left;
                __cpp2rust_tree_insert_10(
                    (*this).header_,
                    _parent,
                    _left,
                    (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
                )
            });
            (*this).size_.prefix_inc();
            return {
                let mut __v: std___cpp2rust_tree_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_tree_iterator_int__true_::constructor_2(
                    &raw mut __v,
                    (base_ptr!(node, __base) as *mut std___cpp2rust_tree_link),
                );
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        (*(*this).header_).parent = std::ptr::null_mut();
        (*(*this).header_).left = (*this).header_;
        (*(*this).header_).right = (*this).header_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __destroy(this: LvalueRef<Self>, mut link: *mut std___cpp2rust_tree_link) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        'loop_: while !((link).is_null()) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
            let mut left: *mut std___cpp2rust_tree_link = (*link).left;
            {
                let __p = (derived_ptr!(link, std___cpp2rust_tree_node_int_, __base)
                    as *mut std___cpp2rust_tree_node_int_);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            link = left;
        }
    }
    unsafe fn __copy(
        mut from: *const std___cpp2rust_tree_link,
        mut parent: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_link {
        let mut top: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
        'loop_: while !((from).is_null()) {
            let mut link: *mut std___cpp2rust_tree_link = (base_ptr!(
                {
                    let __p: *mut std___cpp2rust_tree_node_int_ =
                        Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
                    std___cpp2rust_tree_node_int_::constructor_1_1(
                        __p,
                        LvalueRef::bind(
                            &(*(derived_ptr!(from, std___cpp2rust_tree_node_int_, __base)
                                as *const std___cpp2rust_tree_node_int_))
                                .value,
                        ),
                    );
                    __p
                },
                __base
            )
                as *mut std___cpp2rust_tree_link);
            (*link).red = (*from).red;
            (*link).parent = parent;
            if (top).is_null() {
                top = link;
            } else {
                (*parent).left = link;
            }
            ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
            parent = link;
            from = ((*from).left).cast_const();
        }
        return top;
    }
    unsafe fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
            >,
        >,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        if (((*other).size_) == (0_usize)) {
            return;
        }
        (*(*this).header_).parent = ({
            let _from: *const std___cpp2rust_tree_link = ((*(*other).header_).parent).cast_const();
            let _parent: *mut std___cpp2rust_tree_link = (*this).header_;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__copy ( _from , _parent , )
        });
        (*(*this).header_).left = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).left).left).is_null()) {
            (*(*this).header_).left = (*(*(*this).header_).left).left;
        }
        (*(*this).header_).right = (*(*this).header_).parent;
        'loop_: while !(((*(*(*this).header_).right).right).is_null()) {
            (*(*this).header_).right = (*(*(*this).header_).right).right;
        }
        (*this).size_ = (*other).size_;
    }
    pub unsafe fn insert_37_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        'loop_: while ((first) != (last)) {
            ({
                let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: end_16 ( LvalueRef::bind(this ) , ) ;
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __insert_hint ( LvalueRef::bind(this ) , _hint , { let __p: *mut std___cpp2rust_tree_node_int_  = Box::leak(Box::new(<std___cpp2rust_tree_node_int_ >::zero_init())); std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(& ( * first ) )) ;
__p } , )
            });
            first.prefix_inc();
        }
    }
    unsafe fn __lower_bound_71_int(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let key = (key.as_ptr() as *const i32);
        let mut bound: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
}
        }
        return bound;
    }
    unsafe fn __upper_bound_72_int(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_tree_link {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let key = (key.as_ptr() as *const i32);
        let mut bound: *mut std___cpp2rust_tree_link = (*this).header_;
        let mut link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
        'loop_: while !((link).is_null()) {
            if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
}
        }
        return bound;
    }
}
impl Destructible
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        ({
            let _link: *mut std___cpp2rust_tree_link = (*(*this).header_).parent;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __destroy ( LvalueRef::bind(this ) , _link , )
        });
        {
            let __p = (*this).header_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
            >,
        >,
    ) -> LvalueRef<
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
    > {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        if (((this).cast_const()) != (other)) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: clear ( LvalueRef::bind(this ) , ) ;
            (*this).compare_ = (*other).compare_;
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
        >,
    ) -> LvalueRef<
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
    > {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ );
        if ((this) != (other)) {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: clear ( LvalueRef::bind(this ) , ) ;
            let mut header: *mut std___cpp2rust_tree_link = (*this).header_;
            (*this).header_ = (*other).header_;
            (*this).size_ = (*other).size_;
            (*other).header_ = header;
            (*other).size_ = 0_usize;
            (*this).compare_ = (*other).compare_;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_8(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_33 ( this: LvalueRef<Self> , value: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let value = (value.as_ptr() as *mut (i32, Vec<libc::c_char>) ); { return std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_1(__p, RvalueRef::bind(value )) ;
__p } , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __find_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
link = if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { ( * link ) . left } else { ( * link ) . right } ;
} return parent ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_10 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); { return ( { let _parent: *mut std___cpp2rust_tree_link  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = node ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __attach ( LvalueRef::bind(this ) , _parent , _node , ) } ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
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
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!({ let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_4(__p, LvalueRef::bind(& ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value )) ;
__p } , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::__copy ( ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::__copy ( _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_34_struct_std_pair_int__const_char_ptr__0 ( this: LvalueRef<Self> , value: RvalueRef<(i32, *const libc::c_char) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let value = (value.as_ptr() as *mut (i32, *const libc::c_char) ); return std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_2(__p, RvalueRef::bind(value )) ;
__p } , ) ;
} pub unsafe fn emplace_39_int_const_char__ref_arr2arr ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1 : *const [ libc::c_char ; 2] , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let args_0 = (args_0.as_ptr() as *mut i32 ); return std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init())); std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_3(__p, RvalueRef::bind(args_0 ), args_1 ) ;
__p } , ) ;
} unsafe fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __lower_bound_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: clear ( LvalueRef::bind(this ) , ) ;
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
pub struct std_multimap_int__std_basic_string_char___value_compare {
    compare_: std_less_int_,
}
impl std_multimap_int__std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_> for std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { unsafe fn upcast(__p: *mut std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ) } }
impl Downcast<std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ ) -> *mut std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____  { (derived_ptr!(__p, std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____, __base) as *mut std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ) } }
impl std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ {
    pub __base: std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
}
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_>
    for std_set_int__std_less_int___std_allocator_int__
{
    unsafe fn upcast(
        __p: *mut std_set_int__std_less_int___std_allocator_int__,
    ) -> *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_
    {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ )
    }
}
impl Downcast<std_set_int__std_less_int___std_allocator_int__>
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_,
    ) -> *mut std_set_int__std_less_int___std_allocator_int__ {
        (derived_ptr!(__p, std_set_int__std_less_int___std_allocator_int__, __base)
            as *mut std_set_int__std_less_int___std_allocator_int__)
    }
}
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_9(this: *mut Self, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        {
            temporary!(__tmp_20: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::constructor_5(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_20 = ( * __a0 ) .clone() )) )
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        __a0: ParameterObject<RandomAccessIterator<i32>>,
        __a1: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut RandomAccessIterator<i32>);
        let __a1 = (__a1.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::constructor_3_1(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_21, Constructor::construct((&raw mut __tmp_21), ((__a0 ).bind_rvalue(),)) )) , ParameterObject::bind(temporary!(__tmp_22, Constructor::construct((&raw mut __tmp_22), ((__a1 ).bind_rvalue(),)) )) )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { unsafe fn upcast(__p: *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ) } }
impl Downcast<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ ) -> *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___  { (derived_ptr!(__p, std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___, __base) as *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ) } }
impl std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_P__std_less_P___std_allocator_P__ {
    pub __base: std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_,
}
impl Upcast<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_>
    for std_set_P__std_less_P___std_allocator_P__
{
    unsafe fn upcast(
        __p: *mut std_set_P__std_less_P___std_allocator_P__,
    ) -> *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_)
    }
}
impl Downcast<std_set_P__std_less_P___std_allocator_P__>
    for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_,
    ) -> *mut std_set_P__std_less_P___std_allocator_P__ {
        (derived_ptr!(__p, std_set_P__std_less_P___std_allocator_P__, __base)
            as *mut std_set_P__std_less_P___std_allocator_P__)
    }
}
impl std_set_P__std_less_P___std_allocator_P__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::constructor_1(
            &raw mut (*this).__base,
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_P__std_less_P___std_allocator_P__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_set_P__std_less_P___std_allocator_P__);
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::constructor_7(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_P__std_less_P___std_allocator_P__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_set_P__std_less_P___std_allocator_P__);
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::constructor_8(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__Rev__std_allocator_int__ {
    pub __base: std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_,
}
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_>
    for std_set_int__Rev__std_allocator_int__
{
    unsafe fn upcast(
        __p: *mut std_set_int__Rev__std_allocator_int__,
    ) -> *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_)
    }
}
impl Downcast<std_set_int__Rev__std_allocator_int__>
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_,
    ) -> *mut std_set_int__Rev__std_allocator_int__ {
        (derived_ptr!(__p, std_set_int__Rev__std_allocator_int__, __base)
            as *mut std_set_int__Rev__std_allocator_int__)
    }
}
impl std_set_int__Rev__std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__Rev__std_allocator_int__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_set_int__Rev__std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::constructor_7(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__Rev__std_allocator_int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_set_int__Rev__std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::constructor_8(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn constructor_9(this: *mut Self, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        {
            temporary!(__tmp_23: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::constructor_5(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(__tmp_23 = (*__a0).clone())),
            )
        };
    }
}
pub unsafe fn operator_eq_16(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    let b = (b.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    return ( ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ) == ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ) ) ) && ( __cpp2rust_equal_2 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
pub unsafe fn operator_ne_17(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    let b = (b.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    return !({
        let _a: *const std_set_int__std_less_int___std_allocator_int__ = a;
        operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_lt_18(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    let b = (b.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    return __cpp2rust_less_4(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn swap_19(
    a: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    b: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
) {
    let a = (a.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
    let b = (b.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::swap(
        LvalueRef::bind(&raw mut (*a).__base),
        LvalueRef::bind(&mut (*b).__base),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_multiset_int__std_less_int___std_allocator_int__ {
    pub __base: std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
}
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_>
    for std_multiset_int__std_less_int___std_allocator_int__
{
    unsafe fn upcast(
        __p: *mut std_multiset_int__std_less_int___std_allocator_int__,
    ) -> *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_
    {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ )
    }
}
impl Downcast<std_multiset_int__std_less_int___std_allocator_int__>
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_,
    ) -> *mut std_multiset_int__std_less_int___std_allocator_int__ {
        (derived_ptr!(
            __p,
            std_multiset_int__std_less_int___std_allocator_int__,
            __base
        ) as *mut std_multiset_int__std_less_int___std_allocator_int__)
    }
}
impl std_multiset_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_multiset_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_multiset_int__std_less_int___std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::constructor_7(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_multiset_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_multiset_int__std_less_int___std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::constructor_8(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_9(this: *mut Self, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        {
            temporary!(__tmp_24: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::constructor_5(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_24 = ( * __a0 ) .clone() )) )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
impl P {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return if (((*this).x) != ((*o).x)) {
            (((*this).x) < ((*o).x))
        } else {
            (((*this).y) < ((*o).y))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Rev {
    __empty: u8,
}
impl Rev {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = (this.as_ptr() as *const Rev);
        return ((a) > (b));
    }
}
pub unsafe fn pr_20(c: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>) {
    let c = (c.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
    {
        let mut __begin0 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_14 ( LvalueRef::bind(&raw const ( * c ) . __base ) , ) ;
        let mut __end0 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_17 ( LvalueRef::bind(&raw const ( * c ) . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &__begin0;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let x: *const i32 = &(*((std___cpp2rust_tree_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin0),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (*x));
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin0,
            ));
        }
    }
    libc::printf(
        c"(%zu)\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::size(
            LvalueRef::bind(&raw const (*c).__base),
        )),
    );
}
pub unsafe fn pr_21(c: LvalueRef<Const<std_set_int__Rev__std_allocator_int__>>) {
    let c = (c.as_ptr() as *const std_set_int__Rev__std_allocator_int__);
    {
        let mut __begin0: std___cpp2rust_tree_iterator_int__true_ =
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::begin_14(
                LvalueRef::bind(&raw const (*c).__base),
            );
        let mut __end0: std___cpp2rust_tree_iterator_int__true_ =
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::end_17(
                LvalueRef::bind(&raw const (*c).__base),
            );
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &__begin0;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let x: *const i32 = &(*((std___cpp2rust_tree_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin0),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (*x));
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin0,
            ));
        }
    }
    libc::printf(
        c"(%zu)\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__true_::size(
            LvalueRef::bind(&raw const (*c).__base),
        )),
    );
}
pub unsafe fn pr_22(c: LvalueRef<Const<std_multiset_int__std_less_int___std_allocator_int__>>) {
    let c = (c.as_ptr() as *const std_multiset_int__std_less_int___std_allocator_int__);
    {
        let mut __begin0 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: begin_14 ( LvalueRef::bind(&raw const ( * c ) . __base ) , ) ;
        let mut __end0 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: end_17 ( LvalueRef::bind(&raw const ( * c ) . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &__begin0;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let x: *const i32 = &(*((std___cpp2rust_tree_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin0),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (*x));
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin0,
            ));
        }
    }
    libc::printf(
        c"(%zu)\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_::size(
            LvalueRef::bind(&raw const (*c).__base),
        )),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, (std_set_int__std_less_int___std_allocator_int__), |s| {
        temporary!(__tmp_26: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_25: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_set_int__std_less_int___std_allocator_int__::constructor_9(
            s,
            ParameterObject::bind(temporary!(
                __tmp_25 =
                    CxxInitializerList::new((temporary!(__tmp_26 = [3, 1, 2,]) as *const i32), 3)
            )),
        )
    });
    object!(r, ((std___cpp2rust_tree_iterator_int__true_, bool)), |r| {
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_27 = 2);
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: insert_33 ( LvalueRef::bind(&raw mut s . __base ) , r , RvalueRef ::bind ( & mut __tmp_27 ) , )
        })
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const (r).0,
        )))
        .as_ptr() as *const i32)),
        (((r).1) as i32),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                {
                    temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
                    {
                        let mut __v: (std___cpp2rust_tree_iterator_int__true_, bool) =
                            ZeroInitialization::zero_init();
                        ({
                            temporary!(__tmp_28 = (((i) * (37)) % (101)));
                            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: insert_33 ( LvalueRef::bind(&raw mut s . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_28 ) , )
                        });
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                {
                    temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
                    ({
                        temporary!(__tmp_29 = (((i) * (31)) % (101)));
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: erase_43 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & mut __tmp_29 ) , )
                    })
                };
            }
            i += 3;
        }
    }
    pr_20(LvalueRef::bind(&s));
    let mut it: std___cpp2rust_tree_iterator_int__true_ = {
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_30 = 50);
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: find_49 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & mut __tmp_30 ) , )
        })
    };
    if {
        temporary!(__tmp_31: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &it;
            temporary!(__tmp_31 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut s . __base ) , ) );
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_31))
        })
    } {
        libc::printf(
            c"found %d\n".as_ptr() as *const libc::c_char,
            (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const it,
            )))
            .as_ptr() as *const i32)),
        );
    }
    MoveAssignable::move_assign((& mut it ).bind_lvalue(), (& mut (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & mut (60 ) ) , ) } ) )).bind_rvalue()).as_ptr() ;
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(&raw const it)))
            .as_ptr() as *const i32)),
    );
    std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(&raw mut it));
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(&raw const it)))
            .as_ptr() as *const i32)),
    );
    MoveAssignable::move_assign((& mut it ).bind_lvalue(), (& mut (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut s . __base ) , ) )).bind_rvalue()).as_ptr() ;
    std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(&raw mut it));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(&raw const it)))
            .as_ptr() as *const i32)),
    );
    {
        let mut i : std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: rbegin_19 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
        'loop_: while {
            temporary!(__tmp_32: std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ = ZeroInitialization::zero_init());
            ({
                let _a: *const std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ = &i;
                temporary!(__tmp_32 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: rend_22 ( LvalueRef::bind(&raw mut s . __base ) , ) );
                operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_32))
            })
        } {
            'for_body: {
                libc:: printf ( c"%d " .as_ptr() as *const libc::c_char , ( ( * ((std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const i32 ) ) ) , ) ;
            }
            std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::operator_inc_8(
                LvalueRef::bind(&raw mut i),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        t,
        std_set_int__std_less_int___std_allocator_int__::constructor_3(LvalueRef::bind(&s))
    );
    ({
        let _position: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut t . __base ) , ) ;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::erase_41(
            LvalueRef::bind(&raw mut t.__base),
            _position,
        )
    });
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_set_int__std_less_int___std_allocator_int__ = &t;
            operator_eq_16(LvalueRef::bind(_a), LvalueRef::bind(&s))
        }) as i32),
        (({
            let _a: *const std_set_int__std_less_int___std_allocator_int__ = &s;
            operator_lt_18(LvalueRef::bind(_a), LvalueRef::bind(&t))
        }) as i32),
        (({
            let _a: *const std_set_int__std_less_int___std_allocator_int__ = &t;
            operator_ne_17(LvalueRef::bind(_a), LvalueRef::bind(&s))
        }) as i32),
    );
    assign!(t = RvalueRef(s));
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::size(
            LvalueRef::bind(&raw const t.__base),
        )),
        (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_::size(
            LvalueRef::bind(&raw const s.__base),
        )),
    );
    {
        temporary!(__tmp_34: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_33: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_33 =
                    CxxInitializerList::new((temporary!(__tmp_34 = [5, 6,]) as *const i32), 2)
            );
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: operator_assign_12 ( LvalueRef::bind(&raw mut s . __base ) , ParameterObject::bind(& mut __tmp_33) , )
        })
    };
    swap_19(LvalueRef::bind(&mut s), LvalueRef::bind(&mut t));
    pr_20(LvalueRef::bind(&t));
    object!(n, std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_1());
    {
        temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_basic_string_char___true_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_35 = std::slice::from_raw_parts(
                        (c"b".as_ptr()),
                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: insert_33 ( LvalueRef::bind(&raw mut n . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_35 ) , )
            });
        }
    };
    {
        let mut __v: (
            std___cpp2rust_tree_iterator_std_basic_string_char___true_,
            bool,
        ) = ZeroInitialization::zero_init();
        std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: emplace_39_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut n . __base ) , &raw mut __v , & std::mem::transmute(*b"a\0") , ) ;
    };
    {
        temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_basic_string_char___true_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_36 = std::slice::from_raw_parts(
                        (c"c".as_ptr()),
                        (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: insert_33 ( LvalueRef::bind(&raw mut n . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_36 ) , )
            });
        }
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: begin_13 ( LvalueRef::bind(&raw mut n . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: end_16 ( LvalueRef::bind(&raw mut n . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_basic_string_char___true_ = &__begin1;
            operator_ne_13(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let x: *const Vec<libc::c_char> =
                    &(*((std___cpp2rust_tree_iterator_std_basic_string_char___true_::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *const Vec<libc::c_char>));
                libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*x).as_ptr()));
            }
            std___cpp2rust_tree_iterator_std_basic_string_char___true_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    {
        temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_37 = std::slice::from_raw_parts(
                        (c"a".as_ptr()),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____true_ :: count ( LvalueRef::bind(&raw const n . __base ) , LvalueRef ::bind ( & mut __tmp_37 ) , )
            }),
        )
    };
    object!(
        ps,
        std_set_P__std_less_P___std_allocator_P__::constructor_1()
    );
    {
        temporary!(__tmp_38: P = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_P__true_, bool) =
                ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_38 = P { x: 2, y: 1 });
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ :: insert_33 ( LvalueRef::bind(&raw mut ps . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_38 ) , )
            });
        }
    };
    {
        temporary!(__tmp_39: P = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_P__true_, bool) =
                ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_39 = P { x: 1, y: 5 });
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ :: insert_33 ( LvalueRef::bind(&raw mut ps . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_39 ) , )
            });
        }
    };
    {
        temporary!(__tmp_40: P = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_P__true_, bool) =
                ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_40 = P { x: 1, y: 2 });
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_ :: insert_33 ( LvalueRef::bind(&raw mut ps . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_40 ) , )
            });
        }
    };
    {
        let mut __begin1: std___cpp2rust_tree_iterator_P__true_ =
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::begin_13(
                LvalueRef::bind(&raw mut ps.__base),
            );
        let mut __end1: std___cpp2rust_tree_iterator_P__true_ =
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___true_::end_16(
                LvalueRef::bind(&raw mut ps.__base),
            );
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_P__true_ = &__begin1;
            operator_ne_14(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let p: *const P = &(*((std___cpp2rust_tree_iterator_P__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const P));
                libc::printf(
                    c"(%d,%d)".as_ptr() as *const libc::c_char,
                    ((*p).x),
                    ((*p).y),
                );
            }
            std___cpp2rust_tree_iterator_P__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(d, (std_set_int__Rev__std_allocator_int__), |d| {
        temporary!(__tmp_42: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_41: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_set_int__Rev__std_allocator_int__::constructor_9(
            d,
            ParameterObject::bind(temporary!(
                __tmp_41 =
                    CxxInitializerList::new((temporary!(__tmp_42 = [1, 5, 3,]) as *const i32), 3)
            )),
        )
    });
    pr_21(LvalueRef::bind(&d));
    object!(
        m,
        (std_multiset_int__std_less_int___std_allocator_int__),
        |m| {
            temporary!(__tmp_44: [ i32 ; 4] = ZeroInitialization::zero_init());
            temporary!(__tmp_43: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std_multiset_int__std_less_int___std_allocator_int__::constructor_9(
                m,
                ParameterObject::bind(temporary!(
                    __tmp_43 = CxxInitializerList::new(
                        (temporary!(__tmp_44 = [4, 1, 4, 2,]) as *const i32),
                        4
                    )
                )),
            )
        }
    );
    {
        temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_45 = 4);
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: insert_33 ( LvalueRef::bind(&raw mut m . __base ) , RvalueRef ::bind ( & mut __tmp_45 ) , )
        })
    };
    pr_22(LvalueRef::bind(&m));
    object!(
        e,
        ((
            std___cpp2rust_tree_iterator_int__true_,
            std___cpp2rust_tree_iterator_int__true_
        )),
        |e| {
            temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_46 = 4);
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: equal_range_57 ( LvalueRef::bind(&raw mut m . __base ) , e , LvalueRef ::bind ( & mut __tmp_46 ) , )
            })
        }
    );
    let mut c: i32 = 0;
    {
        let mut i: std___cpp2rust_tree_iterator_int__true_ = (e).0;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &i;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&(e).1))
        }) {
            'for_body: {
                c.postfix_inc();
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        }
    }
    {
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %zu\n".as_ptr() as *const libc::c_char,
            (c),
            ({
                temporary!(__tmp_47 = 4);
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___false_ :: erase_43 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_47 ) , )
            }),
        )
    };
    pr_22(LvalueRef::bind(&m));
    object!(mm, std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1());
    {
        temporary!(__tmp_48: (i32, Vec<libc::c_char>) = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_48 = (
                    (1),
                    (std::slice::from_raw_parts(
                        (c"x".as_ptr()),
                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec())
                )
            );
            std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: insert_33 ( LvalueRef::bind(&raw mut mm . __base ) , RvalueRef ::bind ( & mut __tmp_48 ) , )
        })
    };
    {
        temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_49: (i32, *const libc::c_char) = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_49,
                ({
                    temporary!(__tmp_50 = 0);
                    make_pair_23(
                        &raw mut __tmp_49,
                        RvalueRef::bind(&mut __tmp_50),
                        &std::mem::transmute(*b"y\0"),
                    )
                })
            );
            std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: insert_34_struct_std_pair_int__const_char_ptr__0 ( LvalueRef::bind(&raw mut mm . __base ) , RvalueRef ::bind ( & mut __tmp_49 ) , )
        })
    };
    {
        temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_51 = 1);
            std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: emplace_39_int_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut mm . __base ) , RvalueRef ::bind ( & mut __tmp_51 ) , & std::mem::transmute(*b"z\0") , )
        })
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: begin_13 ( LvalueRef::bind(&raw mut mm . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: end_16 ( LvalueRef::bind(&raw mut mm . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = & __begin1 ;
            operator_ne_15(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_24 : *mut (i32, Vec<libc::c_char>) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ;
                let k: *const i32 = &mut *(*__decomp_24).get_mut::<0>();
                let v: *mut Vec<libc::c_char> = &mut *(*__decomp_24).get_mut::<1>();
                libc::printf(
                    c"%d=%s ".as_ptr() as *const libc::c_char,
                    (*k),
                    ((*v).as_ptr()),
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_53: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());
        match ((& mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_53 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: begin_13 ( LvalueRef::bind(&raw mut mm . __base ) , ) ) ) ) ) , ) ) ).1  as *mut Vec<libc::c_char> ),) { (__tmp_52,) => { {let mut __s = ::std::slice::from_raw_parts((c"w" .as_ptr() ), libc::strlen((c"w" .as_ptr() ))).to_vec(); __s.push(0); (( * __tmp_52 ) ) = __s;} } }
    };
    {
        temporary!(__tmp_55: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_54: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char , ( ((( * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_54 = ( { temporary!(__tmp_55 = 0 ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___false_ :: find_49 ( LvalueRef::bind(&raw mut mm . __base ) , LvalueRef ::bind ( & mut __tmp_55 ) , ) } ) ) ) ) ) , ) ) ).1 ).as_ptr() ) , )
    };
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([9, 8, 9,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(
        fv,
        (std_set_int__std_less_int___std_allocator_int__),
        |fv| {
            temporary!(__tmp_56: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            std_set_int__std_less_int___std_allocator_int__::constructor_7(
                fv,
                ParameterObject::bind(temporary!(__tmp_56 = (v).begin())),
                ParameterObject::bind(temporary!(__tmp_57 = (v).end())),
            )
        }
    );
    pr_20(LvalueRef::bind(&fv));
    object!(back, (CxxVector<i32>), |back| {
        temporary!(__tmp_58: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_59: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
        {
            Constructor::construct((back), ());
            let mut __pos = (*(back)).end();
            CxxVector::<i32 , CxxAllocator<i32> >::insert_iterators( (back).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_58 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(&raw mut fv . __base ) , ) )).bind_parameter_object(), (temporary!(__tmp_59 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___true_ :: end_16 ( LvalueRef::bind(&raw mut fv . __base ) , ) )).bind_parameter_object(), );
        }
    });
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, ((back).size()));
    return 0;
}
pub unsafe fn make_pair_23(
    __return: *mut (i32, *const libc::c_char),
    x: RvalueRef<i32>,
    y: *const [libc::c_char; 2],
) {
    let x = (x.as_ptr() as *mut i32);
    {
        {
            let mut second: *const libc::c_char = (*y).as_ptr();
            __return.write(((*x), (second)));
            return;
        }
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type IndirectionResult = LvalueRef<Const<Vec<libc::c_char>>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const Vec<libc::c_char>)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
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
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_P__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_P__true_ {
    type IndirectionResult = LvalueRef<Const<P>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<P>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const P)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_P__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_P__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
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
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_P__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_P__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_int__true_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_int__true_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
