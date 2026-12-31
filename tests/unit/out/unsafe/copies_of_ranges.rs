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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (CxxVector<i32>, Vec<libc::c_char>) ; type Pointer = *mut (CxxVector<i32>, Vec<libc::c_char>) ; type Reference = LvalueRef<(CxxVector<i32>, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (CxxVector<i32>, Vec<libc::c_char>) ; type Pointer = *const (CxxVector<i32>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(CxxVector<i32>, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_vector_int__std_allocator_int___ {
    __empty: u8,
}
impl std_less_std_vector_int__std_allocator_int___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<CxxVector<i32>>>,
        b: LvalueRef<Const<CxxVector<i32>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_vector_int__std_allocator_int___);
        let a = (a.as_ptr() as *const CxxVector<i32>);
        let b = (b.as_ptr() as *const CxxVector<i32>);
        return LessThanComparable::is_less((a).bind_lvalue_const(), (b).bind_lvalue_const());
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
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}pub unsafe fn __cpp2rust_new_node_0 ( allocator: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)> >>, args: LvalueRef<Const<(CxxVector<i32>, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___{
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *const (CxxVector<i32>, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)> >>, args: RvalueRef<(CxxVector<i32>, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___{
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *mut (CxxVector<i32>, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___,
) {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut std___cpp2rust_tree_node_std_basic_string_char__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_7(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_8(
    __return: *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>>,
) {
    let allocator =
        (allocator.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_9(
    a: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_10(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_12(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_14(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_15(
    allocator: LvalueRef<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_16(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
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
pub struct std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(CxxVector<i32>, Vec<libc::c_char>)>>,
    ) -> LvalueRef<Const<CxxVector<i32>>> {
        let value = (value.as_ptr() as *const (CxxVector<i32>, Vec<libc::c_char>));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ , pub __allocator_ : *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_5 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    pub __allocator_: *mut CxxAllocator<Vec<libc::c_char>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ ); let mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<Vec<libc::c_char>> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<Vec<libc::c_char>>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_basic_string_char__  = ( * this ) . __node_ ; __cpp2rust_delete_6 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { pub position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(CxxVector<i32>, Vec<libc::c_char>) >>, ) { let args = (args.as_ptr() as *const (CxxVector<i32>, Vec<libc::c_char>) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(CxxVector<i32>, Vec<libc::c_char>) >, ) { let args = (args.as_ptr() as *mut (CxxVector<i32>, Vec<libc::c_char>) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (CxxVector<i32>, Vec<libc::c_char>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(std::mem::replace((&mut (*args)), vec![0]));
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
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_basic_string_char__);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
pub unsafe fn __cpp2rust_tree_next_17(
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
pub unsafe fn __cpp2rust_tree_previous_18(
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
pub unsafe fn __cpp2rust_tree_replace_19(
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
pub unsafe fn __cpp2rust_tree_rotate_left_20(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_19(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_21(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_19(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_22(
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
                __cpp2rust_tree_rotate_left_20(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_21(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_21(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_20(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(CxxVector<i32>, Vec<libc::c_char>) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_17 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_17 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (CxxVector<i32>, Vec<libc::c_char>) ; type Pointer = *mut (CxxVector<i32>, Vec<libc::c_char>) ; type Reference = LvalueRef<(CxxVector<i32>, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (CxxVector<i32>, Vec<libc::c_char>) ; type Pointer = *const (CxxVector<i32>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(CxxVector<i32>, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_);
        let mut old: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_17((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_);
        (*this).__link_ = __cpp2rust_tree_previous_18((*this).__link_);
        return LvalueRef::bind(&mut (*this));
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
pub unsafe fn operator_eq_23(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_25(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_26(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_vector_int__std_allocator_int___,
    allocator_: CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(CxxVector<i32>, Vec<libc::c_char>)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(CxxVector<i32>, Vec<libc::c_char>)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_vector_int__std_allocator_int___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (CxxVector<i32>, Vec<libc::c_char>)  = (( * values ) ).begin() ; let _last: *const (CxxVector<i32>, Vec<libc::c_char>)  = (( * values ) ).end() ; std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::insert_42_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_8 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<CxxVector<i32> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const CxxVector<i32> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__lower_bound_79_class_std_vector_int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); __cpp2rust_delete_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); if ( { let _a: *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_25 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__new_75_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (CxxVector<i32>, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<CxxVector<i32> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const CxxVector<i32> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<CxxVector<i32> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const CxxVector<i32> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const CxxVector<i32> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_18 ( parent , ) ;
} return if std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const CxxVector<i32> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const CxxVector<i32> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const CxxVector<i32> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_22 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const CxxVector<i32> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const CxxVector<i32> ) ) , ) ;
;
;
std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : *const (CxxVector<i32>, Vec<libc::c_char>) , mut last : *const (CxxVector<i32>, Vec<libc::c_char>) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___  = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(CxxVector<i32>, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let args = (args.as_ptr() as *const (CxxVector<i32>, Vec<libc::c_char>) ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_vector_int___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(CxxVector<i32>, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let args = (args.as_ptr() as *mut (CxxVector<i32>, Vec<libc::c_char>) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_vector_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<CxxVector<i32> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const CxxVector<i32> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_vector_int__std_allocator_int___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const CxxVector<i32> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub unsafe fn constructor_4_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
{ temporary!(__tmp_4: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_5: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());( { temporary!(__tmp_4, Constructor::construct((&raw mut __tmp_4), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_5, Constructor::construct((&raw mut __tmp_5), ((last ).bind_lvalue_const(),)) ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_42_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_4) , ParameterObject::bind(& mut __tmp_5) , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const Vec<libc::c_char>  = (( * values ) ).begin() ; let _last: *const Vec<libc::c_char>  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_42_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_7 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__count_82_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); __cpp2rust_delete_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_basic_string_char___true_  = & position ; temporary!(__tmp_6 = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_26 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_6 ) , ) } ) } { 'for_body: { ( { let _hint: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  as *mut Vec<libc::c_char>) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
} std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_18 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_22 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); { return { temporary!(__tmp_7: (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_7, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_7 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *mut std___cpp2rust_tree_node_std_basic_string_char__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); 'loop_: while NotEqualComparable::is_not_equal((first ).bind_lvalue_const(), (last ).bind_lvalue_const()) { ( { let _hint: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
PrefixIncrement::prefix_increment((first ).bind_lvalue()).as_ptr() ;
} } pub unsafe fn insert_42_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); 'loop_: while ( ( first ) != ( last ) ) { ( { let _hint: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
first .prefix_inc() ;
} } unsafe fn __new_75_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __count_82_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut last : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__upper_bound_80_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
'loop_: while ( ( link ) != ( last ) ) { 'for_body: { count .prefix_inc() ;
} link = __cpp2rust_tree_next_17 ( link , ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_16 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_12 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_14 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_vector_int___std_basic_string_char___value_compare {
    compare_: std_less_std_vector_int__std_allocator_int___,
}
impl std_map_std_vector_int___std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { pub __base : std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ , }
impl Upcast<std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_> for std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { unsafe fn upcast(__p: *mut std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ) -> *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ) } }
impl Downcast<std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____> for std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_ ) -> *mut std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____  { (derived_ptr!(__p, std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____, __base) as *mut std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ) } }
impl std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ); std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(CxxVector<i32>, Vec<libc::c_char>)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(CxxVector<i32>, Vec<libc::c_char>)> ); { temporary!(__tmp_8: CxxInitializerList<(CxxVector<i32>, Vec<libc::c_char>)> = ZeroInitialization::zero_init());std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_8 = ( * __a0 ) .clone() )) ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { unsafe fn upcast(__p: *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ) } }
impl Downcast<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ ) -> *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___  { (derived_ptr!(__p, std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___, __base) as *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ) } }
impl std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_8(this: *mut Self, __a0: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, __a1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let __a0 = (__a0.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let __a1 = (__a1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); { temporary!(__tmp_9: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_10: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_4_1(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_9, Constructor::construct((&raw mut __tmp_9), ((__a0 ).bind_rvalue(),)) )) , ParameterObject::bind(temporary!(__tmp_10, Constructor::construct((&raw mut __tmp_10), ((__a1 ).bind_rvalue(),)) )) ) } ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); { temporary!(__tmp_11: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_11 = ( * __a0 ) .clone() )) ) } ;
} }
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, (std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____ ), |m| { temporary!(__tmp_13: [ (CxxVector<i32>, Vec<libc::c_char>) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_12: CxxInitializerList<(CxxVector<i32>, Vec<libc::c_char>)> = ZeroInitialization::zero_init());std_map_std_vector_int__std_allocator_int____std_basic_string_char___std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____::constructor_11(m, ParameterObject::bind(temporary!(__tmp_12 = CxxInitializerList::new(((temporary!(__tmp_13 = [ (({ let mut __v: CxxVector<i32>  = ZeroInitialization::zero_init(); Constructor::construct((&raw mut __v), ((& mut (CxxInitializerList::new(((& mut ([ 1 , 2 , ] )  as *const i32 )), 2) )).bind_parameter_object(),)) ;
__v } ), (std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )) , (({ let mut __v: CxxVector<i32>  = ZeroInitialization::zero_init(); Constructor::construct((&raw mut __v), ((& mut (CxxInitializerList::new(((& mut ([ 3 , ] )  as *const i32 )), 1) )).bind_parameter_object(),)) ;
__v } ), (std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )) , ] )  as *const (CxxVector<i32>, Vec<libc::c_char>) )), 2) )) )  });
    object!(v, (CxxVector<(CxxVector<i32>, Vec<libc::c_char>)>), |v| {
        temporary!(__tmp_14: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = (*(v)).end();
            CxxVector::<(CxxVector<i32>, Vec<libc::c_char>) , CxxAllocator<(CxxVector<i32>, Vec<libc::c_char>)> >::insert_iterators( (v).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_14 = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) )).bind_parameter_object(), (temporary!(__tmp_15 = std___cpp2rust_tree_std_vector_int__std_allocator_int____std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____std___cpp2rust_key_of_map_std_vector_int__std_allocator_int____std_basic_string_char____std_less_std_vector_int__std_allocator_int_____std_allocator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) )).bind_parameter_object(), );
        }
    });
    {
        match ((match (({
            (*libcc2rs::cout_unsafe()).put((((v).size()) as u64));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_17,) => {
                (*__tmp_17).put(((((*(v).element((0_usize))).0).size()) as u64));
                &raw mut (*__tmp_17)
            }
        } as *mut Stream),)
        {
            (__tmp_16,) => {
                (*__tmp_16).put_str(&string_bytes((&(*(v).element((1_usize))).1)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1,]) as *const i32), 1)))
                .bind_parameter_object(),
        )
    ));
    let mut p: (CxxVector<i32>, i32) = (((a).clone()), (2));
    let _dtor_p = DestroyGuard::new(&raw mut p);
    object!(
        vv,
        (CxxVector<CxxVector<i32>>),
        |vv| Constructor::construct((vv), ((2_usize), (&mut a).bind_lvalue_const()))
    );
    CxxVector::push_back((&mut vv).bind_lvalue(), (&mut a).bind_lvalue_const());
    &mut *CxxVector::emplace_back(
        (&mut vv).bind_lvalue(),
        (<LvalueRef<CxxVector<i32>>>::bind(&mut a),),
    );
    &mut *CxxVector::emplace_back(
        (&mut vv).bind_lvalue(),
        (<LvalueRef<CxxVector<i32>>>::bind(
            &mut (*(vv).element((0_usize))),
        ),),
    );
    object!(w, (CxxVector<CxxVector<i32>>), |w| {
        temporary!(__tmp_18: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            Constructor::construct((w), ());
            let mut __pos = (*(w)).end();
            CxxVector::<CxxVector<i32>, CxxAllocator<CxxVector<i32>>>::insert_iterators(
                (w).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_18 = (vv).begin())).bind_parameter_object(),
                (temporary!(__tmp_19 = (vv).end())).bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_20: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut w).bind_lvalue(),
            (temporary!(
                __tmp_20,
                Constructor::construct(
                    (&raw mut __tmp_20),
                    ((&mut ((w).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut ((vv).begin())).bind_parameter_object(),
            (&mut ((vv).end())).bind_parameter_object(),
        )
    };
    CxxVector::assign_iterators(
        (&mut w).bind_lvalue(),
        (&mut ((vv).begin())).bind_parameter_object(),
        (&mut ((vv).end())).bind_parameter_object(),
    );
    {
        match (({
            (*libcc2rs::cout_unsafe()).put(((((p).0).size()) as u64));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_21,) => {
                (*__tmp_21).put((((w).size()) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"s".as_ptr()),
        (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(x, (CxxVector<Vec<libc::c_char>>), |x| {
        Constructor::construct((x), ())
    });
    &mut *CxxVector::emplace_back(
        (&mut x).bind_lvalue(),
        (<LvalueRef<Vec<libc::c_char>>>::bind(&mut s),),
    );
    let mut cs: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"cs".as_ptr()),
        (0..).take_while(|&i| *(c"cs".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_cs = DestroyGuard::new(&raw mut cs);
    &mut *CxxVector::emplace_back(
        (&mut x).bind_lvalue(),
        (<RvalueRef<Const<Vec<libc::c_char>>>>::bind(&cs),),
    );
    &mut *CxxVector::emplace_back(
        (&mut x).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (3)),
            <RvalueRef<libc::c_char>>::bind(&mut ('q' as libc::c_char)),
        ),
    );
    &mut *CxxVector::emplace_back(
        (&mut x).bind_lvalue(),
        ((c"lit".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4]),),
    );
    &mut *CxxVector::emplace_back((&mut x).bind_lvalue(), ());
    object!(t, (std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ ), |t| { temporary!(__tmp_22: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_8(t, ParameterObject::bind(temporary!(__tmp_22 = (x ).begin() )) , ParameterObject::bind(temporary!(__tmp_23 = (x ).end() )) )  });
    CxxVector::assign_iterators((& mut x ).bind_lvalue(), (& mut (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(&raw mut t . __base ) , ) )).bind_parameter_object(), (& mut (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(&raw mut t . __base ) , ) )).bind_parameter_object()) ;
    {
        temporary!(__tmp_24: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators((& mut x ).bind_lvalue(), (temporary!(__tmp_24, Constructor::construct((&raw mut __tmp_24), ((& mut ((x ).begin() )).bind_lvalue_const(),)) )).bind_parameter_object(), (& mut (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(&raw mut t . __base ) , ) )).bind_parameter_object(), (& mut (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(&raw mut t . __base ) , ) )).bind_parameter_object())
    };
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (x).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (x).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*e))));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((',' as libc::c_char));
                }
            };
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&cs)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(z, (CxxVector<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> ), |z| Constructor::construct((z), ()) );
    &mut *CxxVector::emplace_back((& mut z ).bind_lvalue(), (<LvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>::bind(& mut t ),)) ;
    &mut *CxxVector::emplace_back(
        (&mut z).bind_lvalue(),
        (
            <RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>>::bind(&mut ((x).begin())),
            <RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>>::bind(&mut ((x).end())),
        ),
    );
    {
        temporary!(__tmp_27: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_26: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ = ZeroInitialization::zero_init());
        CxxVector::push_back((& mut z ).bind_lvalue(), (temporary!(__tmp_25, std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_11(&raw mut __tmp_25, ParameterObject::bind(temporary!(__tmp_26 = CxxInitializerList::new(((temporary!(__tmp_27 = [ std::slice::from_raw_parts((c"i" .as_ptr() ), (0..).take_while(|&i| *(c"i" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 1) )) ) )).bind_rvalue())
    };
    {
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_29 = {
                    ( std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::size ( LvalueRef::bind(&raw const (*(z ).element((1_usize ))) . __base ) , ) as u64 )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_29));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_28,) => {
                    (( * __tmp_28 ) ).put((( ( { let __object = &raw const (*(z ).element((2_usize ))) . __base ; temporary!(__tmp_30 = std::slice::from_raw_parts((c"i" .as_ptr() ), (0..).take_while(|&i| *(c"i" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_30 ) , ) } ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(y, (CxxVector<(Vec<libc::c_char>, CxxVector<i32>)>), |y| {
        Constructor::construct((y), ())
    });
    {
        temporary!(__tmp_31: CxxVector<i32> = ZeroInitialization::zero_init());
        &mut *CxxVector::emplace_back(
            (&mut y).bind_lvalue(),
            (
                (c"k".as_ptr().cast::<[libc::c_char; 2]>() as *const [libc::c_char; 2]),
                <RvalueRef<CxxVector<i32>>>::bind(temporary!(
                    __tmp_31,
                    Constructor::construct(
                        (&raw mut __tmp_31),
                        (
                            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                                .bind_parameter_object(),
                        )
                    )
                )),
            ),
        )
    };
    {
        temporary!(__tmp_32: (Vec<libc::c_char>, CxxVector<i32>) = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut y).bind_lvalue(),
            (temporary!(
                __tmp_32 = (
                    (std::slice::from_raw_parts(
                        (c"l".as_ptr()),
                        (0..).take_while(|&i| *(c"l".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()),
                    ({
                        let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                        Constructor::construct(
                            (&raw mut __v),
                            (
                                (&mut (CxxInitializerList::new((&mut ([3]) as *const i32), 1)))
                                    .bind_parameter_object(),
                            ),
                        );
                        __v
                    })
                )
            ))
            .bind_rvalue(),
        )
    };
    &mut *CxxVector::emplace_back(
        (&mut y).bind_lvalue(),
        (
            <LvalueRef<Vec<libc::c_char>>>::bind(&mut s),
            <LvalueRef<CxxVector<i32>>>::bind(&mut a),
        ),
    );
    {
        let mut __begin1: RandomAccessIterator<(Vec<libc::c_char>, CxxVector<i32>)> = (y).begin();
        let mut __end1: RandomAccessIterator<(Vec<libc::c_char>, CxxVector<i32>)> = (y).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_27: *mut (Vec<libc::c_char>, CxxVector<i32>) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (Vec<libc::c_char>, CxxVector<i32>)));
            let k: *mut Vec<libc::c_char> = &mut *(*__decomp_27).get_mut::<0>();
            let l: *mut CxxVector<i32> = &mut *(*__decomp_27).get_mut::<1>();
            match (({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*k))));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_33,) => {
                    (*__tmp_33).put((((*l).size()) as u64));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    0
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<i32>>,
        (LvalueRef<CxxVector<i32>>,),
        OrphanRuleMarker,
    > for CxxVector<i32>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<i32>>>,
        p: *mut CxxVector<i32>,
        __args: (LvalueRef<CxxVector<i32>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<CxxVector<i32>>);
        let args = (args.as_ptr() as *mut CxxVector<i32>);
        &({
            let __p: *mut CxxVector<i32> = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ((args).bind_lvalue_const(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (LvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (LvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<Const<Vec<libc::c_char>>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Const<Vec<libc::c_char>>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<i32>, RvalueRef<libc::c_char>),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<i32>, RvalueRef<libc::c_char>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut libc::c_char);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(
                vec![(*args_3); ((*args_2) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (*const [libc::c_char; 4],),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (*const [libc::c_char; 4],),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write({
                let mut __tmp_34 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_34),
                    (0..).take_while(|&i| *(__tmp_34).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<libc::c_char>>, (), OrphanRuleMarker>
    for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (),
    ) {
        let () = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(vec![0]);
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self> , (LvalueRef<Self >,), OrphanRuleMarker> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { unsafe fn emplace_construct ( a: LvalueRef<CxxAllocator<Self> >, p: *mut Self , __args: (LvalueRef<Self >,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut CxxAllocator<Self> ); let args = (args.as_ptr() as *mut Self ); & ( { let __p: *mut Self  = (( p as *mut ::libc::c_void ) ).cast(); std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_3(__p, LvalueRef::bind(args )) ;
__p } ) ;
} }
impl Cpp17EmplaceConstructible<CxxAllocator<Self> , (RvalueRef<RandomAccessIterator<Vec<libc::c_char>> >,RvalueRef<RandomAccessIterator<Vec<libc::c_char>> >,), OrphanRuleMarker> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { unsafe fn emplace_construct ( a: LvalueRef<CxxAllocator<Self> >, p: *mut Self , __args: (RvalueRef<RandomAccessIterator<Vec<libc::c_char>> >,RvalueRef<RandomAccessIterator<Vec<libc::c_char>> >,) ) { let (args_2,args_3,) = __args; let a = (a.as_ptr() as *mut CxxAllocator<Self> ); let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let args_3 = (args_3.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); & ( { let __p: *mut Self  = (( p as *mut ::libc::c_void ) ).cast(); { temporary!(__tmp_35: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_36: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_8(__p, ParameterObject::bind(temporary!(__tmp_35, Constructor::construct((&raw mut __tmp_35), ((args_2 ).bind_rvalue(),)) )) , ParameterObject::bind(temporary!(__tmp_36, Constructor::construct((&raw mut __tmp_36), ((args_3 ).bind_rvalue(),)) )) ) } ;
__p } ) ;
} }
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>,
        (*const [libc::c_char; 2], RvalueRef<CxxVector<i32>>),
        OrphanRuleMarker,
    > for (Vec<libc::c_char>, CxxVector<i32>)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>>,
        p: *mut (Vec<libc::c_char>, CxxVector<i32>),
        __args: (*const [libc::c_char; 2], RvalueRef<CxxVector<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>);
        let args_3 = (args_3.as_ptr() as *mut CxxVector<i32>);
        &({
            let __p: *mut (Vec<libc::c_char>, CxxVector<i32>) = (p as *mut ::libc::c_void).cast();
            (__p).write((
                ({
                    let mut __tmp_37 = { (*args_2).as_ptr() };
                    std::slice::from_raw_parts(
                        (__tmp_37),
                        (0..).take_while(|&i| *(__tmp_37).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }),
                ({
                    let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                    Constructor::construct((&raw mut __v), ((args_3).bind_rvalue(),));
                    __v
                }),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>,
        (LvalueRef<Vec<libc::c_char>>, LvalueRef<CxxVector<i32>>),
        OrphanRuleMarker,
    > for (Vec<libc::c_char>, CxxVector<i32>)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>>,
        p: *mut (Vec<libc::c_char>, CxxVector<i32>),
        __args: (LvalueRef<Vec<libc::c_char>>, LvalueRef<CxxVector<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<i32>)>);
        let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
        let args_3 = (args_3.as_ptr() as *mut CxxVector<i32>);
        &({
            let __p: *mut (Vec<libc::c_char>, CxxVector<i32>) = (p as *mut ::libc::c_void).cast();
            (__p).write((((*args_2).clone()), ((*args_3).clone())));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(CxxVector<i32>, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(CxxVector<i32>, Vec<libc::c_char>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (CxxVector<i32>, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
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
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_4(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_3(__return, LvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ( { let _a: *const Self  = a ; operator_eq_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_vector_int__std_allocator_int____std_basic_string_char____false_ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ( { let _a: *const Self  = a ; operator_ne_25 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_24(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
